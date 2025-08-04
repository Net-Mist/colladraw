<script lang="ts">
	// A generic processing node
	// it takes as props:
	// - a list of inputs, each of them with a name and a type
	// - a list of outputs, each of them with a name and a type
	// It will create handle for each of them
	// It will also have a "compute" button that will start the computation
	// of the node, and previous node if they were not computed.
	// Then, output nodes will be automatically created and connected to the output handles.
	// After a computation, the node, and all its inputs, will be frozen. The only authorized action will be to
	// redo a computation, which will generate new outputs with the same inputs (relevant for non-deterministic nodes).

	import {
		Position,
		useNodeConnections,
		useNodesData,
		useSvelteFlow,
		type NodeProps
	} from '@xyflow/svelte';
	import { Handle } from '@xyflow/svelte';
	import BlueButton from '../bases/BlueButton.svelte';
	import TargetHandle from '../handles/TargetHandle.svelte';
	import SourceHandle from '../handles/SourceHandle.svelte';
	import { nodeTypeToInOut } from '$lib/processing_nodes';
	import { spacetimeState } from '$lib/spacetime-service.svelte';
	import { BACKEND_URL } from '$lib/filestorage-service.svelte';
	import { get_source_color } from '$lib/handle_id';

	let { id, type, data }: NodeProps = $props();
	let { inputs, outputs } = nodeTypeToInOut(type);

	console.log('GenericProcessing node created with id:', id, 'and type:', type);

	let containerEl: HTMLDivElement;

	const { updateNodeData, getNode, getEdges, getNodes } = useSvelteFlow();

	const connections = useNodeConnections({
		handleType: 'target'
	});
	let nodeData = useNodesData(connections.current[0]?.source);

	function computeHandler() {
		const edges = getEdges();
		const nodes = getNodes();

		console.log('Computing for node:', id);

		// Get data from connected nodes
		const formData = new FormData();
		const incomingEdges = edges.filter((edge) => edge.target === id);
		incomingEdges.forEach((edge) => {
			const sourceNode = nodes.find((node) => node.id === edge.source);
			// data validation
			if (!sourceNode?.data) {
				console.warn(`Source node with id ${edge.source} not found or has no data.`);
				return;
			}
			if (!sourceNode.data.frozen) {
				console.warn(`Source node with id ${edge.source} is not frozen.`);
				return;
			}

			// note: in case of multiple possible types, we need to extract the correct data name.
			// `input_id` follows the pattern `{data_name1}={data_type1}&{data_name2}={data_type2}&...&{node_id}`
			// find the type of the edge (the type of the source handle)
			let edgeType = edge.sourceHandle?.split('&')[0].split('=')[1];
			if (!edgeType) {
				console.warn(`Edge ${edge} has no source handle type.`);
				return;
			}
			let dataName = edge.targetHandle
				?.split('&')
				.slice(0, -1)
				.map((part) => part.split('='))
				.find(([data_name, data_type]) => data_type === edgeType)?.[0];
			if (!dataName) {
				console.warn(`Edge ${edge} has no target handle data name for type ${edgeType}.`);
				return;
			}
			formData.append(dataName, sourceNode.data.computed);
		});
		console.log('Form data prepared for computation:', Array.from(formData.entries()));
		const response = fetch(BACKEND_URL + `/infer/${type}`, {
			method: 'POST',
			headers: {
				accept: 'application/json'
			},
			body: formData
		})
			.then((res) => {
				if (!res.ok) {
					throw new Error(`Error during computation: ${res.statusText}`);
				}
				console.log('Computation successful, response:', res);
				return res.json();
			})
			.then((result) => {
				console.log('Computation result:', result);
				if (result.endsWith('.png')) {
					spacetimeState.dbConnection?.reducers.createNewConnectedNode(
						id,
						`${outputs[0].id}=${outputs[0].type}&${id}`,
						'input=image',
						'image_result',
						BACKEND_URL + result,
						crypto.randomUUID()
					);
				}
			})
			.catch((error) => {
				console.error('Computation failed:', error);
			});
	}
</script>

<div class="prompt-node-container" bind:this={containerEl}>
	<label for="prompt-input" class="prompt-label">{type}</label>
	<BlueButton text="Compute" onclick={computeHandler} />
</div>

{#each inputs as input, index}
	<TargetHandle id={`${input.id}=${input.type}&${id}`} title={input.label} n={index} />
{/each}
{#each outputs as output, index}
	<SourceHandle id={`${output.id}=${output.type}&${id}`} title={output.label} n={index} />
{/each}

<style>
	.prompt-node-container {
		min-width: 340px;
		display: flex;
		align-items: flex-start;
		flex-direction: column;
		border-radius: 1rem;
		border: 4px solid #8fbaff;
		background: linear-gradient(135deg, #eff6ff 0%, #fff 50%, #f1f5f9 100%);
		padding: 1.25rem;
		background-color: #f3f4f6;
		gap: 0.75rem;
		transition:
			border-color 0.2s,
			box-shadow 0.2s,
			height 0.2s;
		overflow: visible;
	}
	.prompt-node-container:focus-within {
		border-color: #2563eb;
		box-shadow:
			0 0 0 4px #93c5fd33,
			0 4px 16px rgba(30, 64, 175, 0.08);
	}
	.prompt-label {
		font-size: 0.95rem;
		font-weight: 600;
		letter-spacing: 0.03em;
		color: #1d4ed8;
	}

	.compute-button {
		margin-top: 0.5rem;
		padding: 0.5rem 1rem;
		background-color: #2563eb;
		color: white;
		font-weight: 600;
		border: none;
		border-radius: 0.5rem;
		cursor: pointer;
		transition: background-color 0.2s;
	}

	.compute-button:hover {
		background-color: #1d4ed8;
	}

	.compute-button:active {
		background-color: #1e40af;
		transform: translateY(1px);
	}
</style>
