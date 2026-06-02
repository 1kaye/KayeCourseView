<script lang="ts">
    import "../app.css";
    import { configService } from "$lib/services/config.svelte";
    import { onMount } from "svelte";
    import { goto } from "$app/navigation";
    import { page } from "$app/state";
    import { fade } from "svelte/transition";

    let { children } = $props();
    let loaded = $state(false);

    onMount(async () => {
        await configService.load();
        loaded = true;

        if (page.url.pathname === "/") {
            if (configService.config.library_folders.length > 0) {
                goto("/library");
            } else {
                goto("/explorer");
            }
        }
    });
</script>

<div class="min-h-screen bg-bg-main text-text-main font-sans selection:bg-brand-primary/30">
    {#if loaded}
        {#key page.url.pathname}
            <div in:fade={{ duration: 300 }} class="h-screen overflow-hidden">
                {@render children()}
            </div>
        {/key}
    {:else}
        <div class="flex items-center justify-center h-screen" in:fade>
            <div class="animate-spin rounded-full h-12 w-12 border-b-2 border-brand-primary"></div>
        </div>
    {/if}
</div>

<style>
    :global(body) {
        margin: 0;
        padding: 0;
        overflow: hidden;
        user-select: none;
    }
</style>
