The computation graph is made of **nodes** that have **target handles** that receive inputs and **source handles** that send outputs. 
An **edge** connects a **source handle** to a **target handle**.

There are 2 types of nodes:
- **Model node**: a node that represent a model
- **Data node**: a node that represent a data (image, text, ...). These can be **input data nodes** (nodes with only source handles) or **intermediate data nodes** (nodes with both target and source handles).

the list of model node is known by aggregating the models available in every **runners** registered in the system.

# Node

An important property is that nodes become immutable as soon as possible.

for input data nodes, this means that as soon as the user configures it (e.g. by uploading an image), the node becomes immutable. Intermediate data nodes are immutables as soon as they are produced by a model node.
for model nodes, this means that as soon as the model run once, it becomes immutable. If you want to change the model configuration, you need to create a new model node (by cloning the existing one).

notes:
- the list of data nodes is hard-coded, and for each type, a different Svelte component is used to display and configure it.
- the model nodes are dynamic, and a single Svelte component is used to display and configure them. 
- the data stored in a node is never dependent on external data. For instance, an image node will store the image, and then use it. It is never a link to an external image.

# Edges

An edge connects a source handle to a target handle.

# Models

