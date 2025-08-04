<script lang="ts">
    import { onMount } from 'svelte';
	import { spacetimeState, dataState, connectToSpacetime } from '$lib/spacetime-service.svelte';

	import UserSetup from '$lib/components/UserSetup.svelte';
    import {page} from "$app/state";

		import { SvelteFlowProvider } from '@xyflow/svelte';
	import '@xyflow/svelte/dist/style.css';


	import DnDProvider from '$lib/components/DnDProvider.svelte';
	import NodeEditor from '$lib/components/NodeEditor.svelte';

    let board_name = page.params.board_name;
	onMount(async () => {
		await connectToSpacetime(board_name);
	});

    let showBoardInterface = $derived(
        spacetimeState.connected && spacetimeState.identity && spacetimeState.user_name
    );

</script>


{#if showBoardInterface}
<p>
	you are connected as {spacetimeState.user_name}
</p>

<SvelteFlowProvider>
	<DnDProvider>
		<NodeEditor />
	</DnDProvider>
</SvelteFlowProvider>

{:else}
<h1>
	Welcome in board "{board_name}"
</h1>
		<UserSetup />
	{/if}
