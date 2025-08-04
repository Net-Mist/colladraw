<script lang="ts">
  // TODO: this component is useless as we can edit the style of BaseEdge
  import { BaseEdge, getBezierPath, Position, type EdgeProps } from '@xyflow/svelte';

  let { id, sourceX, sourceY, targetX, targetY }: EdgeProps = $props();

  let [edgePath] = $derived(
    getBezierPath({
      sourceX,
      sourceY,
      sourcePosition: Position.Right,
      targetX,
      targetY,
      targetPosition: Position.Left,
    })
  );
</script>

<BaseEdge {id} path={edgePath} />
