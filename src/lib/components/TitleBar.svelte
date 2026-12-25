<script lang="ts">
  import { platform } from "@tauri-apps/plugin-os";
  import { invoke } from "@tauri-apps/api/core";
  import { settingsStore } from "$lib/stores/settings";
  import { Button } from "$lib/components/ui/button/index.js";
  import * as DropdownMenu from "$lib/components/ui/dropdown-menu/index.js";
  import ThemeSwitcher from "./ThemeSwitcher.svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { onMount } from "svelte";
  import {
    Minus,
    Square,
    Copy,
    X,
    Pause,
    Play,
    PanelsTopLeft,
    Ellipsis,
    Settings2,
    Info,
    RefreshCw,
  } from "@lucide/svelte";
  export let isFrozen: boolean;
  export let onPause: (value: boolean) => void;
  let actionError = "";
  let settingsShortcut = "Ctrl+,";
  try {
    if (platform() === "macos") settingsShortcut = "⌘,";
  } catch {
    /* Browser preview. */
  }
  // Windows/Linux: replace the grey native frame with themed controls.
  let custom = false;
  let maximized = false;
  onMount(() => {
    try {
      if (platform() === "macos") return;
      const win = getCurrentWindow();
      custom = true;
      void win.setDecorations(false);
      const sync = () => win.isMaximized().then((m) => (maximized = m));
      void sync();
      let stop = () => {};
      void win.onResized(sync).then((u) => (stop = u));
      return () => stop();
    } catch {
      /* Browser preview. */
    }
  });
  async function command(name: string, args?: Record<string, unknown>) {
    try {
      await invoke(name, args);
      actionError = "";
    } catch (error) {
      actionError = String(error);
    }
  }
</script>

<div
  class={`title-bar flex h-12 shrink-0 items-center gap-3 border-b border-border bg-card ${custom ? "pl-4 pr-0" : "pl-24 pr-4"}`}
  data-tauri-drag-region
>
  <div
    class="pointer-events-none flex items-center gap-2"
    data-tauri-drag-region
  >
    <img src="/32x32.png" alt="" class="size-5" />
    <h1 class="text-sm font-semibold tracking-tight">NeoHtop</h1>
  </div>
  <div class="h-full min-w-4 flex-1" data-tauri-drag-region></div>
  <div class="flex items-center gap-1">
    <span
      class="mr-2 flex items-center gap-1.5 text-xs text-muted-foreground"
      role="status"
      ><span
        class={`size-1.5 rounded-full ${isFrozen ? "bg-muted-foreground" : "bg-[var(--status-running)]"}`}
      ></span>{isFrozen
        ? "Paused"
        : `Live · ${$settingsStore.behavior.refreshRate === 1000 ? 1.5 : $settingsStore.behavior.refreshRate / 1000}s`}</span
    >
    <Button
      variant={isFrozen ? "secondary" : "ghost"}
      size="icon-sm"
      aria-label={isFrozen ? "Resume updates" : "Pause updates"}
      title={isFrozen ? "Resume updates" : "Pause updates"}
      aria-pressed={isFrozen}
      onclick={() => onPause(!isFrozen)}
      >{#if isFrozen}<Play />{:else}<Pause />{/if}</Button
    >
    <Button
      variant="ghost"
      size="icon-sm"
      aria-label="Open menu-bar overview"
      title="Menu-bar overview"
      onclick={() => command("show_companion")}><PanelsTopLeft /></Button
    >
    <div class="mx-1 h-4 w-px bg-border"></div>
    <ThemeSwitcher />
    <DropdownMenu.Root
      ><DropdownMenu.Trigger
        >{#snippet child({ props })}<Button
            {...props}
            variant="ghost"
            size="icon-sm"
            aria-label="NeoHtop menu"><Ellipsis /></Button
          >{/snippet}</DropdownMenu.Trigger
      >
      <DropdownMenu.Content align="end" class="w-60">
        <DropdownMenu.Item onclick={() => command("open_settings")}
          ><Settings2 />Settings…<DropdownMenu.Shortcut
            >{settingsShortcut}</DropdownMenu.Shortcut
          ></DropdownMenu.Item
        >
        <DropdownMenu.Separator />
        <DropdownMenu.Item
          onclick={() => command("open_about", { check: false })}
          ><Info />About NeoHtop</DropdownMenu.Item
        >
        <DropdownMenu.Item
          onclick={() => command("open_about", { check: true })}
          ><RefreshCw />Check for updates…</DropdownMenu.Item
        >
        <DropdownMenu.Separator /><DropdownMenu.Item
          onclick={() => command("quit_app")}>Quit NeoHtop</DropdownMenu.Item
        >
      </DropdownMenu.Content>
    </DropdownMenu.Root>
    {#if custom}
      <div class="mx-1 h-4 w-px bg-border"></div>
      <div class="flex h-12 items-stretch">
        <button
          class="win-btn"
          aria-label="Minimize"
          onclick={() => getCurrentWindow().minimize()}
          ><Minus class="size-4" /></button
        >
        <button
          class="win-btn"
          aria-label={maximized ? "Restore" : "Maximize"}
          onclick={() => getCurrentWindow().toggleMaximize()}
          >{#if maximized}<Copy class="size-3.5" />{:else}<Square
              class="size-3.5"
            />{/if}</button
        >
        <button
          class="win-btn win-close"
          aria-label="Close"
          onclick={() => getCurrentWindow().close()}
          ><X class="size-4" /></button
        >
      </div>
    {/if}
  </div>
</div>
{#if actionError}<div
    role="alert"
    class="flex shrink-0 items-center justify-between gap-3 border-b border-border bg-card px-4 py-2 text-xs text-destructive"
  >
    <span>{actionError}</span><Button
      variant="ghost"
      size="sm"
      onclick={() => (actionError = "")}>Dismiss</Button
    >
  </div>{/if}

<style>
  .win-btn {
    display: flex;
    width: 46px;
    align-items: center;
    justify-content: center;
    color: var(--muted-foreground);
    transition: background 0.1s;
  }
  .win-btn:hover {
    background: var(--accent);
    color: var(--foreground);
  }
  .win-close:hover {
    background: var(--destructive);
    color: #fff;
  }
</style>
