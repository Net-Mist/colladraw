<script lang="ts">
	// Runway GEN-4 Video Node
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

	let { id, data }: NodeProps = $props();
	let containerEl: HTMLDivElement;

	const { updateNodeData, getNode, getEdges, getNodes } = useSvelteFlow();

	const connections = useNodeConnections({
		handleType: 'target'
	});
	let nodeData = useNodesData(connections.current[0]?.source);
	let text = $derived.by(() => {
		console.log(nodeData.current);
		return nodeData.current?.data?.text || '';
	});

	function computeHandler() {
		const edges = getEdges();
		const nodes = getNodes();
		const incomingEdges = edges.filter((edge) => edge.target === id);

		console.log('Computing for Video GEN-4 node:', id);
		console.log('Connected input nodes:');

		let textual_prompt = '';
		let image_url = '';

		// Get data from connected nodes
		incomingEdges.forEach((edge) => {
			const sourceNode = nodes.find((node) => node.id === edge.source);

			// data validation
			if (!sourceNode) {
				console.warn(`Source node with id ${edge.source} not found.`);
				return;
			}
			if (!sourceNode.data) {
				console.warn(`Source node with id ${edge.source} has no data.`);
				return;
			}
			if (!sourceNode.data.frozen) {
				console.warn(`Source node with id ${edge.source} is not frozen.`);
				return;
			}

			if (sourceNode.data.type === 'text') {
				textual_prompt = sourceNode.data.computed;
			} else if (sourceNode.data.type === 'image') {
				image_url = sourceNode.data.computed;
			} else {
				console.warn(`Unsupported data type from node ${sourceNode.id}:`, sourceNode.data.type);
			}
		});

		if (!textual_prompt && !image_url) {
			console.warn('No valid input data found for Video GEN-4 node.');
			return;
		}

		console.log("Start video generation with the following inputs:");
		console.log('Textual prompt:', textual_prompt);
		console.log('Image URL:', image_url);
		console.log('Current node data:', data);
	}
</script>

<div class="prompt-node-container" bind:this={containerEl}>
	<label for="prompt-input" class="prompt-label">Runway Video GEN-4 {text}</label>
	<BlueButton text="Compute" onclick={computeHandler} />
</div>
<SourceHandle id="video|output" />

<TargetHandle
	id="image|text|input"
	title="Input for Video Gen4 Node.Maximum 1 image and 1 prompt allowed."
/>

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
