<script lang="ts">
	import { useSvelteFlow, type NodeProps } from '@xyflow/svelte';
	import LoadShowImage from '../LoadShowImage.svelte';
	import SourceHandle from '../handles/SourceHandle.svelte';
	import { spacetimeState } from '$lib/spacetime-service.svelte';

	let { id, data }: NodeProps = $props();
	let { updateNodeData } = useSvelteFlow();
	let freeze = (value: any) => {
		updateNodeData(id, { computed: value, frozen: true });
		spacetimeState.dbConnection?.reducers.freezeNodeData(id, value);
	}
	let containerEl: HTMLDivElement;
</script>

<div class="prompt-node-container" bind:this={containerEl}>
	<label for="prompt-input" class="prompt-label">Image</label>
	<LoadShowImage
		buttonText="Load Image"
		acceptTypes="image/*"
		maxWidth="100%"
		maxHeight="auto"
		bind:imageUrl={
			// get
			() => data.computed || '',
			// set
			(value) => {
				freeze(value);
				// updateNodeData(id, { computed: value, frozen: true });
				// note that the update is not immediate, it takes a few 10ms
			}
		}
	/>
</div>
<SourceHandle id="output=image&{id}" title="Output" />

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
</style>
