<script lang="ts">
	import { onMount } from 'svelte';
	import { connectToSpacetime } from './spacetime-service.svelte';
	import { spacetimeState, dataState } from '$lib/spacetime-service.svelte';

	import ChatInterface from './components/ChatInterface.svelte';
	import UserSetup from './components/UserSetup.svelte';

	let showChatInterface = $derived(
    spacetimeState.connected && spacetimeState.identity
  );

	onMount(async () => {
		await connectToSpacetime("bo_board");
	});
</script>

<main>
	<h1>Colladraw Chat</h1>

	{#if showChatInterface}
		<ChatInterface />
	{:else}
		<UserSetup />
	{/if}
</main>

<style>
	main {
		max-width: 800px;
		margin: 0 auto;
		padding: 20px;
		height: 100%;
		display: flex;
		flex-direction: column;
	}

	h1 {
		text-align: center;
		margin-bottom: 20px;
	}
</style>
