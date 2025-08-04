<script lang="ts">
	import { dataState } from '$lib/spacetime-service.svelte';

	let usersList = $derived(Array.from(dataState.users.values()).map((user) => user.name));
</script>

<div class="users-list">
	<h3>Online Users</h3>
	<p>
		{#if usersList.length > 0}
			{usersList.join(', ')}
		{:else}
			No users online
		{/if}
	</p>
</div>

<style>
	.users-list {
		padding: 10px;
		background-color: #f7f7f7;
		border-radius: 8px;
		margin-bottom: 16px;
	}

	h3 {
		margin-top: 0;
		margin-bottom: 8px;
		font-size: 1rem;
		font-weight: bold;
	}

	p {
		margin: 0;
		font-size: 0.9rem;
	}
</style>
