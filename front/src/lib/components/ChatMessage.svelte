<script lang="ts">
  import type { Message } from '$lib/module_bindings';
  import { dataState } from '$lib/spacetime-service.svelte';

  export let message: Message;
  export let isSelf = false;

  // Format timestamp to a readable format
  function formatTimestamp(timestamp: Date): string {
    return timestamp.toLocaleTimeString([], {
      hour: '2-digit',
      minute: '2-digit',
      hour12: true
    });
  }

  // Get sender name from users store
  $: sender = dataState.users.get(message.sender.toHexString());
  $: senderName = sender ? sender.name : 'Unknown User';
  $: messageTime = formatTimestamp(message.sent.toDate());
</script>

<div class="message {isSelf ? 'self' : ''}">
  <div class="message-info">
    <strong>{senderName}</strong> - {messageTime}
  </div>
  <div class="message-content">
    {message.text}
  </div>
</div>

<style>
  .message {
    padding: 8px 12px;
    margin-bottom: 8px;
    border-radius: 8px;
    background-color: #f1f1f1;
    max-width: 80%;
  }

  .message.self {
    background-color: #dcf8c6;
    margin-left: auto;
  }

  .message-info {
    font-size: 0.8rem;
    margin-bottom: 4px;
    color: #666;
  }

  .message-content {
    word-break: break-word;
  }
</style>
