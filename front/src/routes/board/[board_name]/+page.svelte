<script lang="ts">
	import { onMount } from 'svelte';

	import UserSetup from '$lib/components/UserSetup.svelte';
	import { page } from '$app/state';

	import { SvelteFlowProvider } from '@xyflow/svelte';
	import '@xyflow/svelte/dist/style.css';

	import DnDProvider from '$lib/components/DnDProvider.svelte';
	import NodeEditor from '$lib/components/NodeEditor.svelte';
	import { backendState, dataState, connectToBackend } from '$lib/backend-service.svelte';

	let boardName = page.params.board_name;
	onMount(async () => {
		if (backendState.connected == false) {
			await connectToBackend(boardName);
		}
	});

	let showBoardInterface = $derived(backendState.connected);

	let otherUsers = $derived.by(() => {
		console.log("derive dataState.users")
		return Array.from(dataState.users.values()).map(user => user.name + "(connected=" + user.online + ")").join(', ')
	})
</script>

{#if showBoardInterface}
	<p>
		you are connected as {backendState.userName}.
	</p>
	<p>
		Other users are: {otherUsers}
	</p>

	<SvelteFlowProvider>
		<DnDProvider>
			<NodeEditor />
		</DnDProvider>
	</SvelteFlowProvider>
{:else}
	<UserSetup {boardName} />
{/if}
