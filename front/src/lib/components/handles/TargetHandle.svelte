<script lang="ts">
	import { get_css_colors } from '$lib/handle_id';
	import { Position, useSvelteFlow, type NodeProps } from '@xyflow/svelte';
	import { Handle } from '@xyflow/svelte';

	let { id, title, n=0 } = $props();
	let bg_color = get_css_colors(id);
	let top = $derived.by(() => {
		return 32 + n * 32;
	});
</script>

<Handle
	type="target"
	position={Position.Left}
	{id}
    {title}
	style="background: {bg_color}; width: 18px; height: 18px; top: {top}px;"
/>
