<script lang="ts">
    import { invoke } from "@tauri-apps/api/core";
    import { configService } from "$lib/services/config.svelte";
    import { goto } from "$app/navigation";
    import { fade, slide } from "svelte/transition";

    interface FileEntry {
        name: string;
        path: string;
        is_dir: boolean;
    }

    let currentPath = $state("");
    let entries = $state<FileEntry[]>([]);
    let loading = $state(true);
    let error = $state<string | null>(null);

    let selectedPaths = $state<string[]>([]);

    async function loadDirectory(path: string) {
        loading = true;
        error = null;
        selectedPaths = [];
        try {
            const result = await invoke<FileEntry[]>("list_directory", { path });
            entries = result;
            currentPath = path;
        } catch (e: any) {
            error = e.toString();
        } finally {
            loading = false;
        }
    }

    function toggleSelection(path: string) {
        if (selectedPaths.includes(path)) {
            selectedPaths = selectedPaths.filter(p => p !== path);
        } else {
            selectedPaths = [...selectedPaths, path];
        }
    }

    function goBack() {
        if (!currentPath) return;
        const parts = currentPath.split(/[\\/]/).filter(Boolean);
        if (parts.length <= 1 && (currentPath.includes(":") || currentPath.startsWith("/"))) {
            loadDirectory("");
        } else {
            parts.pop();
            const parent = parts.join("\\") + (parts.length > 0 ? "\\" : "");
            loadDirectory(parent);
        }
    }

    async function addSelectedCourses() {
        if (selectedPaths.length === 0) return;
        for (const path of selectedPaths) {
            await configService.addLibraryFolder(path);
        }
        goto("/library");
    }

    $effect(() => {
        loadDirectory("");
    });
</script>

<div class="h-screen flex flex-col overflow-hidden" in:fade={{ duration: 300 }}>
    <!-- Header -->
    <header class="p-4 border-b border-border-main flex items-center justify-between bg-bg-surface">
        <div class="flex items-center gap-4 flex-1 min-w-0">
            <button 
                onclick={goBack}
                disabled={!currentPath}
                aria-label="Go back"
                class="p-2 hover:bg-hover-main rounded-lg disabled:opacity-30 transition-colors"
            >
                <svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m12 19-7-7 7-7"/><path d="M19 12H5"/></svg>
            </button>
            <h1 class="text-sm font-medium truncate text-text-muted">
                {currentPath || "Browse to your Courses folder"}
            </h1>
        </div>
        
        {#if selectedPaths.length > 0}
            <button 
                onclick={addSelectedCourses}
                class="ml-4 px-4 py-2 bg-brand-primary hover:bg-brand-primary-hover text-text-inverse rounded-lg font-medium transition-all shadow-sm flex items-center gap-2"
            >
                <svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14"/><path d="M12 5v14"/></svg>
                Add {selectedPaths.length} Course{selectedPaths.length > 1 ? 's' : ''}
            </button>
        {/if}
    </header>

    <!-- Content -->
    <main class="flex-1 overflow-y-auto p-4 custom-scrollbar">
        {#if loading}
            <div class="flex items-center justify-center h-full">
                <div class="animate-spin rounded-full h-8 w-8 border-b-2 border-brand-primary"></div>
            </div>
        {:else if error}
            <div class="flex flex-col items-center justify-center h-full text-brand-error">
                <p>{error}</p>
                <button onclick={() => loadDirectory("")} class="mt-4 text-brand-primary hover:underline">Reset to root</button>
            </div>
        {:else}
            <div class="grid grid-cols-1 sm:grid-cols-2 md:grid-cols-3 lg:grid-cols-4 gap-3">
                {#each entries as entry}
                    <div class="relative group">
                        <button 
                            onclick={() => entry.is_dir && loadDirectory(entry.path)}
                            class="w-full flex items-center gap-3 p-3 pr-12 rounded-xl border border-border-main hover:border-brand-primary/50 hover:bg-brand-surface group transition-all text-left {selectedPaths.includes(entry.path) ? 'border-brand-primary bg-brand-surface' : ''}"
                        >
                            <div class="p-2 rounded-lg bg-bg-accent group-hover:bg-brand-primary/10 text-text-muted group-hover:text-brand-primary transition-colors {selectedPaths.includes(entry.path) ? 'bg-brand-primary/10 text-brand-primary' : ''}">
                                {#if entry.is_dir}
                                    <svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 20h16a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.93a2 2 0 0 1-1.66-.9l-.82-1.2A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13c0 1.1.9 2 2 2Z"/></svg>
                                {:else}
                                    <svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/><path d="M10 9H8"/><path d="M16 13H8"/><path d="M16 17H8"/></svg>
                                {/if}
                            </div>
                            <span class="truncate text-sm font-medium group-hover:text-brand-primary transition-colors {selectedPaths.includes(entry.path) ? 'text-brand-primary' : ''}">
                                {entry.name}
                            </span>
                        </button>
                        
                        {#if entry.is_dir}
                            <button 
                                onclick={(e) => { e.stopPropagation(); toggleSelection(entry.path); }}
                                aria-label="Select course"
                                class="absolute right-3 top-1/2 -translate-y-1/2 w-6 h-6 flex items-center justify-center rounded border transition-all {selectedPaths.includes(entry.path) ? 'bg-brand-primary border-brand-primary text-text-inverse' : 'bg-bg-surface border-border-main text-text-muted hover:border-brand-primary hover:text-brand-primary'}"
                            >
                                <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round" class={selectedPaths.includes(entry.path) ? '' : 'opacity-0 group-hover:opacity-100'}><path d="M20 6 9 17l-5-5"/></svg>
                            </button>
                        {/if}
                    </div>
                {/each}
            </div>
        {/if}
    </main>

    <!-- Footer Action -->
    {#if configService.config.library_folders.length > 0}
        <footer class="p-4 border-t border-border-main bg-bg-surface flex justify-center">
            <button 
                onclick={() => goto("/library")}
                class="text-sm text-text-muted hover:text-brand-primary transition-colors flex items-center gap-2"
            >
                <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="7" height="7" x="3" y="3" rx="1"/><rect width="7" height="7" x="14" y="3" rx="1"/><rect width="7" height="7" x="14" y="14" rx="1"/><rect width="7" height="7" x="3" y="14" rx="1"/></svg>
                Back to Library
            </button>
        </footer>
    {/if}
</div>

<style>
    .custom-scrollbar::-webkit-scrollbar {
        width: 6px;
    }
    .custom-scrollbar::-webkit-scrollbar-track {
        background: transparent;
    }
    .custom-scrollbar::-webkit-scrollbar-thumb {
        background: var(--border-main);
        border-radius: 10px;
    }
    .custom-scrollbar::-webkit-scrollbar-thumb:hover {
        background: var(--text-muted);
    }
</style>
