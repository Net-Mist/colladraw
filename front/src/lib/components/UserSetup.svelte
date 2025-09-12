<script lang="ts">
	import { connectToBackend, setUserName } from '$lib/backend-service.svelte';

	let { boardName } = $props();

	let nameInput = $state('');

	// Join the chat by setting the user's name
	function joinChat() {
		const name = nameInput.trim();
		if (!name) return;
		setUserName(name);
		connectToBackend(boardName);
	}

	// Handle enter key press
	function handleKeyPress(event: KeyboardEvent) {
		if (event.key === 'Enter') {
			joinChat();
		}
	}
</script>

<div class="user-setup">
	<h2>Join the Board {boardName}</h2>

	<div class="input-group">
		<input
			type="text"
			placeholder="Enter your name"
			bind:value={nameInput}
			onkeypress={handleKeyPress}
		/>
		<button onclick={joinChat}> Join </button>
	</div>
</div>

<style>
	.user-setup {
		max-width: 400px;
		margin: 0 auto;
		padding: 20px;
		text-align: center;
		background-color: #f7f7f7;
		border-radius: 8px;
		box-shadow: 0 2px 5px rgba(0, 0, 0, 0.1);
	}

	h2 {
		margin-top: 0;
	}

	.input-group {
		display: flex;
		gap: 8px;
		margin-top: 16px;
	}

	input {
		flex-grow: 1;
		padding: 8px 12px;
		border: 1px solid #ccc;
		border-radius: 4px;
	}

	input:disabled {
		background-color: #e9e9e9;
	}

	button {
		padding: 8px 16px;
		background-color: #4a7bff;
		color: white;
		border: none;
		border-radius: 4px;
		cursor: pointer;
	}

	button:hover:not(:disabled) {
		background-color: #3a6ae0;
	}

	button:disabled {
		background-color: #a0a0a0;
		cursor: not-allowed;
	}
</style>
