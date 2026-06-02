<script lang="ts">
    import { invoke } from "@tauri-apps/api/core";
    import { convertFileSrc } from "@tauri-apps/api/core";
    import { getCurrentWindow } from "@tauri-apps/api/window";
    import { configService } from "$lib/services/config.svelte";
    import { page } from "$app/state";
    import { goto } from "$app/navigation";
    import { fade, slide } from "svelte/transition";
    import { onMount, onDestroy } from "svelte";

    interface Video {
        name: string;
        path: string;
        subtitle_path: string | null;
    }

    interface Section {
        name: string;
        videos: Video[];
    }

    let coursePath = $state(page.url.searchParams.get("path") || "");
    let sections = $state<Section[]>([]);
    let currentVideo = $state<Video | null>(null);
    let loading = $state(true);
    let sidebarOpen = $state(true);
    let expandedSections = $state<Record<string, boolean>>({});
    let subtitleUrl = $state<string | null>(null);

    let isPinned = $state(false);
    let showSubtitleSettings = $state(false);
    let videoElement = $state<HTMLVideoElement | null>(null);

    async function loadCourse() {
        if (!coursePath) return;
        loading = true;
        try {
            sections = await invoke<Section[]>("scan_course_content", {
                coursePath,
            });
            if (sections.length > 0) {
                expandedSections[sections[0].name] = true;
                if (!currentVideo && sections[0].videos.length > 0) {
                    selectVideo(sections[0].videos[0]);
                }
            }
        } catch (e) {
            console.error("Failed to load course content", e);
        } finally {
            loading = false;
        }
    }

    function toggleSection(name: string) {
        expandedSections[name] = !expandedSections[name];
    }

    async function selectVideo(video: Video) {
        currentVideo = video;
        if (subtitleUrl) {
            URL.revokeObjectURL(subtitleUrl);
            subtitleUrl = null;
        }
        if (video.subtitle_path) {
            try {
                const vttContent = await invoke<string>("get_vtt_subtitles", {
                    path: video.subtitle_path,
                });
                const blob = new Blob([vttContent], { type: "text/vtt" });
                subtitleUrl = URL.createObjectURL(blob);
            } catch (e) {
                console.error("Failed to load subtitles", e);
            }
        }
    }

    async function togglePin() {
        isPinned = !isPinned;
        await getCurrentWindow().setAlwaysOnTop(isPinned);
    }

    function handleVolumeChange(e: Event) {
        const target = e.target as HTMLVideoElement;
        configService.updateVolume(target.volume);
    }

    function toggleWatched(path: string) {
        configService.toggleWatched(path);
    }

    // Click outside handler for subtitle settings
    function handleClickOutside(event: MouseEvent) {
        const target = event.target as HTMLElement;
        if (
            showSubtitleSettings &&
            !target.closest(".subtitle-settings-container") &&
            !target.closest(".subtitle-settings-trigger")
        ) {
            showSubtitleSettings = false;
        }
    }

    onMount(() => {
        loadCourse();
        window.addEventListener("click", handleClickOutside);
    });

    onDestroy(async () => {
        window.removeEventListener("click", handleClickOutside);
        if (isPinned) {
            await getCurrentWindow().setAlwaysOnTop(false);
        }
    });
</script>

<div class="h-screen flex overflow-hidden bg-bg-main">
    <!-- Sidebar -->
    <aside
        class="flex flex-col border-r border-border-main bg-bg-sidebar transition-all duration-300 ease-in-out shrink-0"
        style="width: 240px; margin-left: {sidebarOpen ? '0' : '-240px'}"
    >
        <header
            class="p-3 border-b border-border-main flex items-center justify-between min-w-60"
        >
            <button
                onclick={() => goto("/library")}
                class="text-text-muted hover:text-brand-primary transition-colors flex items-center gap-2 text-xs font-medium"
            >
                <svg
                    xmlns="http://www.w3.org/2000/svg"
                    width="14"
                    height="14"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="2"
                    stroke-linecap="round"
                    stroke-linejoin="round"><path d="m15 18-6-6 6-6" /></svg
                >
                Library
            </button>
        </header>

        <div class="flex-1 overflow-y-auto custom-scrollbar min-w-60">
            {#if loading}
                <div class="flex items-center justify-center p-8">
                    <div
                        class="animate-spin rounded-full h-6 w-6 border-b-2 border-brand-primary"
                    ></div>
                </div>
            {:else}
                <div class="p-1.5 space-y-1">
                    {#each sections as section}
                        <div class="rounded-lg overflow-hidden">
                            <button
                                onclick={() => toggleSection(section.name)}
                                class="w-full flex items-center gap-2 p-2 hover:bg-hover-main transition-colors text-left"
                            >
                                <svg
                                    xmlns="http://www.w3.org/2000/svg"
                                    width="14"
                                    height="14"
                                    viewBox="0 0 24 24"
                                    fill="none"
                                    stroke="currentColor"
                                    stroke-width="2"
                                    stroke-linecap="round"
                                    stroke-linejoin="round"
                                    class="transition-transform duration-200 {expandedSections[
                                        section.name
                                    ]
                                        ? 'rotate-90'
                                        : ''} shrink-0"
                                >
                                    <path d="m9 18 6-6-6-6" />
                                </svg>
                                <span
                                    class="text-[10px] font-bold uppercase tracking-wider text-text-muted truncate"
                                >
                                    {section.name}
                                </span>
                            </button>

                            {#if expandedSections[section.name]}
                                <div
                                    transition:slide={{ duration: 200 }}
                                    class="space-y-0.5 mt-0.5"
                                >
                                    {#each section.videos as video}
                                        <div
                                            class="w-full flex items-start gap-2.5 py-1.5 px-3 hover:bg-brand-surface group transition-all text-left {currentVideo?.path ===
                                            video.path
                                                ? 'bg-brand-surface border-r-2 border-brand-primary'
                                                : ''}"
                                        >
                                            <div
                                                class="shrink-0 mt-0.5 relative"
                                            >
                                                <button
                                                    onclick={() =>
                                                        toggleWatched(
                                                            video.path,
                                                        )}
                                                    class="w-4 h-4 rounded-full border-2 transition-colors flex items-center justify-center {configService.config.watched_videos.includes(
                                                        video.path,
                                                    )
                                                        ? 'bg-brand-primary border-brand-primary text-text-inverse'
                                                        : 'border-border-main group-hover:border-brand-primary'}"
                                                    aria-label="Mark as watched"
                                                >
                                                    {#if configService.config.watched_videos.includes(video.path)}
                                                        <svg
                                                            xmlns="http://www.w3.org/2000/svg"
                                                            width="10"
                                                            height="10"
                                                            viewBox="0 0 24 24"
                                                            fill="none"
                                                            stroke="currentColor"
                                                            stroke-width="4"
                                                            stroke-linecap="round"
                                                            stroke-linejoin="round"
                                                            ><path
                                                                d="M20 6 9 17l-5-5"
                                                            /></svg
                                                        >
                                                    {/if}
                                                </button>
                                            </div>
                                            <button
                                                onclick={() =>
                                                    selectVideo(video)}
                                                class="flex-1 text-xs font-medium line-clamp-2 leading-tight text-left {currentVideo?.path ===
                                                video.path
                                                    ? 'text-brand-primary'
                                                    : 'text-text-main'}"
                                            >
                                                {video.name}
                                            </button>
                                        </div>
                                    {/each}
                                </div>
                            {/if}
                        </div>
                    {/each}
                </div>
            {/if}
        </div>
    </aside>

    <!-- Main Content -->
    <main class="flex-1 flex flex-col relative overflow-hidden group/main">
        <!-- Floating Buttons (Auto-hide) -->
        <div
            class="absolute top-4 left-4 z-50 flex gap-2 opacity-0 group-hover/main:opacity-100 transition-opacity duration-300"
        >
            <button
                onclick={() => (sidebarOpen = !sidebarOpen)}
                class="p-2 bg-bg-surface/80 backdrop-blur border border-border-main rounded-lg shadow-sm hover:text-brand-primary transition-all"
                title="Toggle Sidebar"
            >
                <svg
                    xmlns="http://www.w3.org/2000/svg"
                    width="18"
                    height="18"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="2"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                >
                    <rect width="18" height="18" x="3" y="3" rx="2" /><path
                        d="M9 3v18"
                    />
                    {#if !sidebarOpen}<path d="m14 9 3 3-3 3" />{/if}
                </svg>
            </button>

            <button
                onclick={togglePin}
                class="p-2 bg-bg-surface/80 backdrop-blur border border-border-main rounded-lg shadow-sm transition-all {isPinned
                    ? 'text-brand-primary border-brand-primary'
                    : 'hover:text-brand-primary'}"
                title={isPinned ? "Unpin Window" : "Pin Window (Always on Top)"}
            >
                <svg
                    xmlns="http://www.w3.org/2000/svg"
                    width="18"
                    height="18"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="2"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    ><line x1="12" x2="12" y1="17" y2="22" /><path
                        d="M5 17h14v-1.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V6a3 3 0 0 0-3-3 3 3 0 0 0-3 3v4.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24Z"
                    /></svg
                >
            </button>
        </div>

        <!-- Video Area -->
        <div
            class="flex-1 bg-black flex items-center justify-center relative group"
        >
            {#if currentVideo}
                {#key currentVideo.path}
                    <video
                        bind:this={videoElement}
                        class="w-full h-full object-contain"
                        controls
                        autoplay
                        crossorigin="anonymous"
                        volume={configService.config.volume}
                        onvolumechange={handleVolumeChange}
                        controlsList="nodownload"
                        disablePictureInPicture
                        style="--cue-font-size: {configService.config
                            .subtitle_font_size}%; --cue-bg-opacity: {configService
                            .config.subtitle_bg_opacity}"
                    >
                        <source
                            src={convertFileSrc(currentVideo.path)}
                            type="video/mp4"
                        />
                        {#if subtitleUrl}
                            <track
                                label="English"
                                kind="subtitles"
                                srclang="en"
                                src={subtitleUrl}
                                default
                            />
                        {/if}
                    </video>
                {/key}
            {:else}
                <div class="text-text-muted flex flex-col items-center gap-4">
                    <svg
                        xmlns="http://www.w3.org/2000/svg"
                        width="64"
                        height="64"
                        viewBox="0 0 24 24"
                        fill="none"
                        stroke="currentColor"
                        stroke-width="1"
                        stroke-linecap="round"
                        stroke-linejoin="round"
                        class="opacity-20"
                        ><circle cx="12" cy="12" r="10" /><path
                            d="m10 8 6 4-6 4V8z"
                        /></svg
                    >
                    <p class="text-sm font-medium">
                        Select a video to start learning
                    </p>
                </div>
            {/if}
        </div>

        <!-- Footer -->
        {#if currentVideo}
            <footer
                class="p-4 border-t border-border-main bg-bg-surface flex items-center justify-between"
            >
                <div class="flex items-center gap-3 overflow-hidden">
                    <h2 class="text-sm font-bold text-text-main truncate">
                        {currentVideo.name}
                    </h2>
                    {#if currentVideo.subtitle_path}
                        <span
                            class="text-[10px] px-1 bg-bg-accent rounded text-text-muted border border-border-main font-bold"
                            >CC</span
                        >
                    {/if}
                </div>

                <div class="flex items-center gap-2">
                    <button
                        onclick={() =>
                            (showSubtitleSettings = !showSubtitleSettings)}
                        class="subtitle-settings-trigger p-2 hover:bg-hover-main rounded-lg text-text-muted hover:text-brand-primary transition-colors"
                        title="Subtitle Settings"
                    >
                        <svg
                            xmlns="http://www.w3.org/2000/svg"
                            width="18"
                            height="18"
                            viewBox="0 0 24 24"
                            fill="none"
                            stroke="currentColor"
                            stroke-width="2"
                            stroke-linecap="round"
                            stroke-linejoin="round"
                            ><path d="M7 16V4" /><path d="M7 4h12v12H7z" /><path
                                d="M10 8h4"
                            /><path d="M10 12h4" /><path d="M3 8v12h12" /></svg
                        >
                    </button>
                </div>
            </footer>
        {/if}

        <!-- Subtitle Settings Modal-like Popup -->
        {#if showSubtitleSettings}
            <div
                transition:fade={{ duration: 150 }}
                class="subtitle-settings-container absolute bottom-16 right-4 p-4 bg-bg-surface border border-border-main rounded-xl shadow-xl w-64 z-50 space-y-4"
            >
                <div class="flex items-center justify-between">
                    <h3
                        class="text-xs font-bold uppercase tracking-wider text-text-muted"
                    >
                        Subtitle Settings
                    </h3>
                    <button
                        onclick={() => (showSubtitleSettings = false)}
                        aria-label="Close"
                        class="text-text-muted hover:text-brand-error"
                    >
                        <svg
                            xmlns="http://www.w3.org/2000/svg"
                            width="14"
                            height="14"
                            viewBox="0 0 24 24"
                            fill="none"
                            stroke="currentColor"
                            stroke-width="2"
                            stroke-linecap="round"
                            stroke-linejoin="round"
                            ><path d="M18 6 6 18" /><path d="m6 6 12 12" /></svg
                        >
                    </button>
                </div>

                <div class="space-y-3">
                    <div class="space-y-1.5">
                        <div
                            class="flex justify-between text-[10px] font-medium"
                        >
                            <span class="text-text-muted">Font Size</span>
                            <span class="text-brand-primary font-bold"
                                >{configService.config
                                    .subtitle_font_size}%</span
                            >
                        </div>
                        <input
                            type="range"
                            min="50"
                            max="200"
                            step="10"
                            bind:value={configService.config.subtitle_font_size}
                            oninput={() => configService.save()}
                            class="w-full accent-brand-primary h-1.5 bg-bg-accent rounded-lg appearance-none cursor-pointer"
                        />
                    </div>

                    <div class="space-y-1.5">
                        <div
                            class="flex justify-between text-[10px] font-medium"
                        >
                            <span class="text-text-muted"
                                >Background Opacity</span
                            >
                            <span class="text-brand-primary font-bold"
                                >{Math.round(
                                    configService.config.subtitle_bg_opacity *
                                        100,
                                )}%</span
                            >
                        </div>
                        <input
                            type="range"
                            min="0"
                            max="1"
                            step="0.1"
                            bind:value={
                                configService.config.subtitle_bg_opacity
                            }
                            oninput={() => configService.save()}
                            class="w-full accent-brand-primary h-1.5 bg-bg-accent rounded-lg appearance-none cursor-pointer"
                        />
                    </div>
                </div>
            </div>
        {/if}
    </main>
</div>

<style>
    .custom-scrollbar::-webkit-scrollbar {
        width: 4px;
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

    /* Dynamic Subtitle Styling */
    video::cue {
        background-color: rgba(0, 0, 0, var(--cue-bg-opacity));
        color: white;
        font-family: inherit;
        font-size: var(--cue-font-size);
    }
</style>
