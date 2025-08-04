<script lang="ts">
	import { useDnD } from './DnDProvider.svelte';

	const type = useDnD();

	const onDragStart = (event: DragEvent, nodeType: string) => {
		if (!event.dataTransfer) {
			return null;
		}

		type.current = nodeType;

		event.dataTransfer.effectAllowed = 'move';
	};
</script>

<aside>
	<div class="nodes-container">
		<div
			class="input-node node"
			on:dragstart={(event) => onDragStart(event, 'prompt')}
			draggable={true}
		>
			Prompt Node
		</div>
		<div
			class="default-node node"
			on:dragstart={(event) => onDragStart(event, 'image')}
			draggable={true}
		>
			Image Node
		</div>

		<!-- <div
			class="default-node node"
			on:dragstart={(event) => onDragStart(event, 'videogen4')}
			draggable={true}
		>
			Runway Video Gen4 Node
		</div> -->

		<div
			class="default-node node"
			on:dragstart={(event) => onDragStart(event, 'flux_kontext')}
			draggable={true}
		>
			Flux Kontext Node
		</div>
		
		<div
			class="default-node node"
			on:dragstart={(event) => onDragStart(event, 'aura_sr')}
			draggable={true}
		>
			Aura SR Node
		</div>

		<div
			class="default-node node"
			on:dragstart={(event) => onDragStart(event, 'fake_kontext')}
			draggable={true}
		>
			Fake Kontext Node
		</div>
		<div
			class="default-node node"
			on:dragstart={(event) => onDragStart(event, 'hypir')}
			draggable={true}
		>
			Hypir Node
		</div>
	</div>
</aside>

<style>
	aside {
		width: 100%;
		background: #fff;
		font-size: 12px;
		display: flex;
		flex-direction: column;
		justify-content: center;
		align-items: center;
	}

	.label {
		margin: 1rem 0;
		font-size: 0.9rem;
	}

	.nodes-container {
		display: flex;
		align-items: center;
		justify-content: center;
	}

	.node {
		margin: 0.5rem;
		border: 1px solid #111;
		padding: 0.5rem 1rem;
		font-weight: 700;
		border-radius: 5px;
		cursor: grab;
	}
</style>
