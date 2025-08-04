<script lang="ts">
	import { BACKEND_URL, upload } from '$lib/filestorage-service.svelte';
	let {
		buttonText = 'Load Image',
		acceptTypes = 'image/*',
		maxWidth = '100%',
		maxHeight = 'auto',
        imageUrl = $bindable(''),
	} = $props();

	// State variables
	// let imageLoaded = $state(false);
	let imageLoaded = $derived(imageUrl !== '');
	// let imageUrl = $state('');
	let fileInput: HTMLInputElement;

	// Handle file selection
	function handleFileSelected(event: Event) {
		const input = event.target as HTMLInputElement;
		if (input.files && input.files[0]) {
			const file = input.files[0];
			const reader = new FileReader();

			reader.onload = (e) => {
				// send the image on the backend and get the URL
				upload(file).then((url) => {
					console.log('Image uploaded successfully:', url);
					imageUrl = BACKEND_URL + url;
					imageLoaded = true;
				}).catch((error) => {
					console.error('Error uploading image:', error);
				});
			};

			reader.readAsDataURL(file);
		}
	}

	// Trigger file input click when button is clicked
	function triggerFileInput() {
		fileInput.click();
	}
</script>

<div class="image-loader">
	{#if imageLoaded}
		<img
			src={imageUrl}
			alt="Loaded"
			style="max-width: {maxWidth}; max-height: {maxHeight};"
		/>
	{:else}
		<button onclick={triggerFileInput}>{buttonText}</button>
		<input
			bind:this={fileInput}
			type="file"
			accept={acceptTypes}
			onchange={handleFileSelected}
			style="display: none;"
		/>
	{/if}
</div>

<style>
	.image-loader {
		display: inline-block;
        max-width: 300px;
	}

	button {
		padding: 8px 16px;
		background-color: #4caf50;
		color: white;
		border: none;
		border-radius: 4px;
		cursor: pointer;
		font-size: 16px;
	}

	button:hover {
		background-color: #45a049;
	}

	img {
		display: block;
		border-radius: 4px;
	}
</style>
