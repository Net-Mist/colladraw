<script lang="ts">
	// implementation notes:
	// - stroke is the color
	import { getBezierPath, Position, useConnection } from '@xyflow/svelte';
	import { get_source_color } from '../../handle_id';

	const connection = useConnection();

	let path = $derived.by(() => {
		const { from, to } = connection.current;
		if (!from || !to) {
			return '';
		}
		return getBezierPath({
			sourceX: from.x,
			sourceY: from.y,
			sourcePosition: Position.Right,
			targetX: to.x,
			targetY: to.y,
			targetPosition: Position.Left
		});
	});

	let color = $derived.by(() => {
		const handleId = connection.current.fromHandle?.id;
		if (!handleId) {
			return '#000'; // default color if no handle ID
		}
		return get_source_color(handleId);
	});
</script>

{#if connection.current.inProgress}
	<path fill="none" stroke-width={1.5} class="animated" stroke={color} d={path} />
	<circle
		cx={connection.current.to.x}
		cy={connection.current.to.y}
		fill="#fff"
		r={3}
		stroke={color}
		stroke-width={1.5}
	/>
{:else}
	<path fill="none" stroke-width={1.5} class="animated" stroke={color} d={path} />
{/if}
