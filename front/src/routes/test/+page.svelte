<script lang="ts">
	import { SvelteFlowProvider } from '@xyflow/svelte';
	import '@xyflow/svelte/dist/style.css';


	import DnDProvider from '$lib/components/DnDProvider.svelte';
	import NodeEditor from '$lib/components/NodeEditor.svelte';


</script>

<SvelteFlowProvider>
	<DnDProvider>
		<NodeEditor />
	</DnDProvider>
</SvelteFlowProvider>
