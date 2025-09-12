<script lang="ts">
	import { useSvelteFlow, type NodeProps } from '@xyflow/svelte';
	import { onMount } from 'svelte';
	import BlueButton from '../bases/BlueButton.svelte';
	import SourceHandle from '../handles/SourceHandle.svelte';
	import { spacetimeState } from '$lib/spacetime-service.svelte';
	import { freezeNodeData, updateNodeValue } from '$lib/backend-service.svelte';

	let { id, data }: NodeProps = $props();
	let { updateNodeData } = useSvelteFlow();
	let freeze = (value: any) => {
		updateNodeData(id, { computed: value, frozen: true });
		freezeNodeData(id, value);
	};

	let textareaEl: HTMLTextAreaElement;
	let containerEl: HTMLDivElement;

	function resizeNode() {
		if (textareaEl && containerEl) {
			textareaEl.style.height = 'auto';
			textareaEl.style.height = textareaEl.scrollHeight + 28 + 'px';
			containerEl.style.height = 'auto';
			containerEl.style.height = textareaEl.scrollHeight + 56 + 'px'; // 56px for label and padding
		}
	}
	// Initial resize to set the correct height
	onMount(() => {
		resizeNode();
	});

	function computeHandler() {
		console.log('Current node data:', data);
		freeze(data.computed);
		resizeNode();
	}
</script>

<div class="prompt-node-container" bind:this={containerEl}>
	<label for="prompt-input" class="prompt-label">Prompt</label>
	{#if data.frozen}
		<p>{data.computed}</p>
	{:else}
		<textarea
			id="prompt-input"
			rows="1"
			bind:this={textareaEl}
			bind:value={data.computed}
			placeholder="Enter your prompt here..."
			oninput={(evt) => {
				updateNodeData(id, { computed: evt.target.value });
				resizeNode();
			}}
			onblur={(evt) => {
				updateNodeValue(id, evt.target.value);
			}}
			style="overflow:hidden;"
		></textarea>
		<BlueButton text="set" onclick={computeHandler} />
	{/if}
</div>
<SourceHandle id="output=text&{id}" title="Output" />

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
	textarea {
		resize: none;
		font-size: 1rem;
		background: #fff;
		color: #0f172a;
		border-radius: 0.5rem;
		border: 1px solid #bfdbfe;
		outline: none;
		box-shadow: 0 1px 2px rgba(30, 41, 59, 0.04);
		transition:
			box-shadow 0.2s,
			height 0.2s;
		width: 100%;
	}
	textarea:focus {
		box-shadow: 0 0 0 2px #93c5fd;
	}
	textarea::placeholder {
		color: #94a3b8;
	}
</style>
