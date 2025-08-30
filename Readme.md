# Colladraw

A collaborative tool to draw anything, thanks to AI.

## Running

The main development environemnt is managed by Nix. You can start it with

```sh
NIXPKGS_ALLOW_UNFREE=1 nix develop --impure
```

At some point, I will write a dockerfile.

note that on some server, setting `vm.swappiness = 0` could lead to a lot of gain

## Implementation notes

### Code Gen

> Why generating the fastapi endpoint ? Why not a more generic code ?

Because having a nice `/docs` endpoint with correct fields is nice. Of course, we could had implemented generic endpoints with a documentation that generate itself when calling the `build_*_endpoint`, but it makes the code less readable,
and less linter/type-checker/ai-friendly. (having the type-checker automatically validate the `model_inference` inputs is such a nice feature... and so complex to do with python introspection)

> Why generating the `*Processing.svelte` component ? Why not a more generic code ?

There is a `GenericProcessing.svelte` component. It has a `type` props, and create the full component based on this type. However everytime the `nodes` state is updated, the front will recompute all generic component. This turns out to be costly.

And yes, I know that Sveltflow doesn't recommand to have a fully reactive `nodes` state, but as in our case it is a derivated state, I was not cleaver enough to find another solution. 


(And yes, I really like metaprogramming...)

### Runners

Runners are the backend services that will run the models.

They need to implement:

- A `/health` endpoint to check if the service is running.
- A `/busy` endpoint to check if the service is busy. Currently, a runner can run only one model at a time.
- A `/models` endpoint to list the available models. The response is a JSON object of list of `ServingModel` as defined in `colladraw_py/domain.py`.
- A `/infer/{model_label}` endpoint to run the model. The request body is a `multipart/form-data` with field matching the definition of the model in the `colladraw_py/domain.py` file.


### Python version

3.11 because it is the one in the `pytorch/pytorch:2.7.1-cuda12.8-cudnn9-devel` docker image

### Handles

Source handle have a strict defined type. From this type, a color is infered
Target handle have a strict list of types (for instance a video generation node can take a text and an image input). If a single type is defined, then the color is simple to infer. If several types are possible, then a gradient of all the colors is used.

Additionnal metadata are used to separate the different target handles (for instance a video generation node can take an image input `first_frame` and a second one `last_frame`).

`id` follows the pattern `{data_name1}={data_type1}&{data_name2}={data_type2}&...&{node_id}`.
If an handle can process a single kind of data, then it will be `{data_name}={data_type}&{node_id}`

`data_type` can be

- `image` (color green)
- `text` (color blue)
- `video` (color red)
- `binary_mask`
- `depth_map`

for more details, see the file `handle_id.ts`

### Nodes

3 kinds of nodes are defined: input, processing and output.

Nodes contains data. The data format is :

```
{
  type: used to select the correct Svelte component. It also matches a model name in case of processing nodes
  frozen: boolean, indicating if the computed data can still change
  computed: null or the actual data, encoded as string
}
```

As soon as the value is computed, the node is freezed.
A compute can be trigger by calling the action directly on the node, or on any child node.

The node id is a string `{node_type}={uuid}`

### Edges

the edges id is a string `{source_handle_id}|{target_handle_id}`

### State sharing

Spacetime DB is used to share state between clients.
When a client does an operation on a node, the data flow is:

- The value of the SvelteFlow state is updated (to get optimistic UI)
- A call to the corresponding Spacetime DB reducer is done. 
- Spacetime checks for the validity of the operation, mutate the database and share the change to all other clients
- Clients `dataState` is updated
- This state is derivated to compute the new value of SvelteFlow state

Currently implemented:
- [x] New node
- [x] Delete node
- [x] Move node
- [ ] Compute node
- [ ] Link

### Asset saving
All assets (images, 3D object, ...) are stored by the backend server.
2 endpoints are important:
- `/upload` to upload a file. This file will be saved with a new name `{base_filename}_{uuid.uuid4()}{file_extension}`
- `/files/{filename}` to download a file


### Calling services

#### HuggingFace runner

Possible solutions:

- Direct call from front to hf_runner. User could configure which runner to call.
- Or have another server that redirect the call to the runner

I need a server in any case for serving images and video

#### Runway

the call will be done from the front, with user API key.

## TODO

- [x] Color edge base on handle color
- [ ] New node "video gen (Runway GEN-4)"
  - [x] inputs: prompt, first frame
  - [x] output: video
  - [ ] Display the video in the node when done
  - [ ] button to load a video
  - [ ] button to see the hyprparameters
- [ ] New node "image gen (Runway GEN-4)"
  - inputs: prompt, images (several inputs allowed)
  - output: image
  - display the image in the node when done
  - button to load an image
  - button to see the hyprparameters
- [ ] New node on edge drop (https://svelteflow.dev/examples/nodes/add-node-on-edge-drop)
- [ ] Persiste graph state on DB
- [ ] SnapGrid

- [ ] explore https://github.com/deepbeepmeep/mmgp?tab=readme-ov-file. For instance see https://github.com/Tencent-Hunyuan/Hunyuan3D-2.1/issues/15 for Hunyuan3D-2.1

- [x] uv config with parts for differnet runnes/backend/....

Runner

- [ ] Only serve model that successfully loaded (for GPU limitation)
- [ ] change naive front to allow for 2 endpoints for model taking both files and metadata as input

Infra

- [ ] have a mecanism to check nix health to evaluate if it is save to update the flake
- [ ] nix-uv link ?
- [ ] better linter than pre-commit ?
  - [ ] treefmt difference with ruff check ?
  - [ ] rust linter ?

Models

- [ ] Test https://github.com/danielgatis/rembg
- [ ] Test Torch compile with Mega-cache of Triton kernel (https://docs.pytorch.org/tutorials/recipes/torch_compile_caching_tutorial.html)
  - https://docs.pytorch.org/tutorials/recipes/recipes/profiler_recipe.html
  - https://pytorch.org/blog/presenting-flux-fast-making-flux-go-brrr-on-h100s/
  - More on quantization: https://github.com/pytorch/ao/blob/main/torchao/quantization/README.md


### Quantization results
| Method                               | Model Load Time | Image Gen Time | VRAM Used  | Global RAM Used | 
|--------------------------------------|-----------------|----------------|------------|-----------------|
| Full Flux Model                      | 6 s             | 35 s           | 39.4 G     | 7.28 G          |
| CPU Offload                          | 1.4 s           | 60.5 s         | 26.7 G     | 40 G            |
| HF Layerwise Casting                 | 6 s             | 35 s           | 31 G       | 8 G             |
| Torchao Quantization (First Run)     | 66 s (60s quant)| 40 s           | 23.3 G     | 21 G            |
| Torchao Quantization (Second Run)    | 23 s            | 38.86 s        | 23.3 G     | 13 G            |
| Torchao Quant. + CPU Offloading      | 13.9 s          | 53.35 s        | 15.2 G     | 25.8 G          |
| TorchCompile (First Run)             | 6 s             | 831 s          | 38.2 G     | 8 G             |
| TorchCompile (Second Run)            | 6 s             | 38 s           | 38.2 G     | 8 G             |
| Quantization + TorchCompile          | 6 s             | -              | -          | -               |


### Super Resolution
- https://github.com/XPixelGroup/HYPIR
- https://github.com/XPixelGroup/DiffBIR
- https://huggingface.co/fal/AuraSR-v2
