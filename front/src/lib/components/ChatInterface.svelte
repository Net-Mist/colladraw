<script lang="ts">
  import { onMount } from 'svelte';
  import ChatMessage from './ChatMessage.svelte';
  import UserList from './UserList.svelte';
  import { spacetimeState, dataState } from '$lib/spacetime-service.svelte';

  let messageInput = $state('');
  let messagesContainer: HTMLElement;

  // Send a message
  function sendMessage() {
    const messageText = messageInput.trim();
    if (!messageText) return;

    spacetimeState.dbConnection?.reducers.sendMessage(messageText);
    messageInput = '';
  }

  function scrollToBottom() {
    if (messagesContainer) {
      messagesContainer.scrollTop = messagesContainer.scrollHeight;
    }
  }

  // Handle enter key press
  function handleKeyPress(event: KeyboardEvent) {
    if (event.key === 'Enter') {
      sendMessage();
    }
  }

  onMount(() => {
    scrollToBottom();
  });
</script>

<div class="chat-container">
  <UserList />

  <div class="messages-container" bind:this={messagesContainer}>
    {#each dataState.messages as message}
      <ChatMessage
        {message}
        isSelf={message.sender.toHexString() === (spacetimeState.identity?.toHexString() || '')}
      />
    {/each}
  </div>

  <div class="input-container">
    <input
      type="text"
      placeholder="Type a message..."
      bind:value={messageInput}
      onkeypress={handleKeyPress}
    />
    <button onclick={sendMessage}>Send</button>
  </div>
</div>

<style>
  .chat-container {
    display: flex;
    flex-direction: column;
    height: 100%;
    max-width: 600px;
    margin: 0 auto;
  }

  .messages-container {
    flex-grow: 1;
    overflow-y: auto;
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    max-height: 400px;
  }

  .input-container {
    display: flex;
    padding: 8px;
    gap: 8px;
    border-top: 1px solid #e1e1e1;
  }

  input {
    flex-grow: 1;
    padding: 8px 12px;
    border: 1px solid #ccc;
    border-radius: 4px;
  }

  button {
    padding: 8px 16px;
    background-color: #4a7bff;
    color: white;
    border: none;
    border-radius: 4px;
    cursor: pointer;
  }

  button:hover {
    background-color: #3a6ae0;
  }
</style>
