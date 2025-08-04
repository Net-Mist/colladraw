<script lang="ts">
	let { text, onclick } = $props();
</script>

<button class="compute-button" onclick={onclick}>{text}</button>

<style>
	button {
		margin-top: 0.5rem;
		padding: 0.5rem 1rem;
		background-color: #2563eb;
		color: white;
		font-weight: 600;
		border: none;
		border-radius: 0.5rem;
		cursor: pointer;
		transition: background-color 0.2s;
	}

	button:hover {
		background-color: #1d4ed8;
	}

	button:active {
		background-color: #1e40af;
		transform: translateY(1px);
	}
</style>
