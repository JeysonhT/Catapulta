<script lang="ts">
  import { AppWindow } from "@lucide/svelte";
  import { getAppIcon } from "../lib/icons";

  let { path }: { path: string } = $props();
  let icon = $state<string | null>(null);

  $effect(() => {
    let active = true;
    icon = null;
    getAppIcon(path).then((data) => {
      if (active) icon = data;
    });
    return () => {
      active = false;
    };
  });
</script>

{#if icon}
  <img src={icon} alt="" class="h-4 w-4 shrink-0" />
{:else}
  <AppWindow class="h-4 w-4 shrink-0 text-neutral-500" />
{/if}
