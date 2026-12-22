<script lang="ts">
  /** A small screen with the window in the place an action gives it. */
  const { preview }: { preview: [number, number, number, number] } = $props();
  const [x, y, width, height] = $derived(preview.map((part) => `${part * 100}%`));
</script>

<span class="screen" aria-hidden="true"><span class="area"><span class="window" style:left={x} style:top={y} style:width={width} style:height={height}></span></span></span>

<style>
  .screen { flex: none; display: block; width: 62px; height: 40px; padding: 3px; border: 1.5px solid var(--muted); border-radius: 7px; }
  .area { position: relative; display: block; height: 100%; }
  .window { position: absolute; border-radius: 3px; background: var(--accent); }
  @media (prefers-reduced-motion: no-preference) {
    .window { transition: left 0.2s ease-out, top 0.2s ease-out, width 0.2s ease-out, height 0.2s ease-out; }
  }
</style>
