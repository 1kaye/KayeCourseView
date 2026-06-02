<script lang="ts">
    import { invoke } from "@tauri-apps/api/core";
    import { configService } from "$lib/services/config.svelte";
    import { goto } from "$app/navigation";
    import { fade } from "svelte/transition";
    import { onMount } from "svelte";

    interface Course {
        name: string;
        path: string;
        progress: number; 
    }

    let courses = $state<Course[]>([]);
    let loading = $state(true);

    async function calculateProgress(coursePath: string): Promise<number> {
        try {
            const sections: any[] = await invoke("scan_course_content", {
                coursePath,
            });
            let totalVideos = 0;
            let watchedCount = 0;

            for (const section of sections) {
                for (const video of section.videos) {
                    totalVideos++;
                    if (
                        configService.config.watched_videos.includes(video.path)
                    ) {
                        watchedCount++;
                    }
                }
            }

            return totalVideos > 0
                ? Math.round((watchedCount / totalVideos) * 100)
                : 0;
        } catch (e) {
            return 0;
        }
    }

    async function loadLibrary() {
        loading = true;
        const allCourses: Course[] = [];

        for (const folder of configService.config.library_folders) {
            const name = folder.split(/[\\/]/).filter(Boolean).pop() || folder;
            const progress = await calculateProgress(folder);
            allCourses.push({ name, path: folder, progress });
        }

        courses = allCourses.sort((a, b) => a.name.localeCompare(b.name));
        loading = false;
    }

    function openCourse(path: string) {
        goto(`/course?path=${encodeURIComponent(path)}`);
    }

    async function removeCourse(path: string) {
        if (confirm("Remove this course from library?")) {
            await configService.removeLibraryFolder(path);
            await loadLibrary();
        }
    }

    onMount(() => {
        loadLibrary();
    });
</script>

<div class="h-screen flex flex-col overflow-hidden" in:fade={{ duration: 300 }}>
    <!-- Header -->
    <header
        class="p-4 border-b border-border-main flex items-center justify-between bg-bg-surface"
    >
        <h1 class="text-xl font-bold text-text-main flex items-center gap-2">
            <svg
                xmlns="http://www.w3.org/2000/svg"
                width="1em"
                height="1em"
                viewBox="0 0 24 24"
            >
                <path d="M0 0h24v24H0z" fill="none" />
                <g
                    fill="none"
                    stroke="var(--color-brand-primary)"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    stroke-width="1.5"
                >
                    <rect
                        width="3.998"
                        height="15"
                        x="2.75"
                        y="4.504"
                        rx="1.5"
                    />
                    <rect
                        width="3.998"
                        height="15"
                        x="9.201"
                        y="4.504"
                        rx="1.5"
                    />
                    <path
                        d="M15.267 8.378c-.165-.615.2-1.247.814-1.411l1.038-.278c.614-.165 1.245.2 1.41.814l2.681 10.014a1.15 1.15 0 0 1-.814 1.41l-1.038.279a1.15 1.15 0 0 1-1.41-.815z"
                    />
                </g>
            </svg>
            Library
        </h1>
        <button
            onclick={() => goto("/explorer")}
            class="p-2 hover:bg-hover-main rounded-lg text-text-muted hover:text-brand-primary transition-colors"
            title="Add more courses"
        >
            <svg
                xmlns="http://www.w3.org/2000/svg"
                width="1em"
                height="1em"
                viewBox="0 0 24 24"
            >
                <path d="M0 0h24v24H0z" fill="none" />
                <path
                    fill="var(--color-brand-primary)"
                    d="M13 14h2v-3h3V9h-3V6h-2v3h-3v2h3zm-5 4q-.825 0-1.412-.587T6 16V4q0-.825.588-1.412T8 2h12q.825 0 1.413.588T22 4v12q0 .825-.587 1.413T20 18zm0-2h12V4H8zm-4 6q-.825 0-1.412-.587T2 20V6h2v14h14v2zM8 4v12z"
                />
            </svg>
        </button>
    </header>

    <!-- Content -->
    <main class="flex-1 overflow-y-auto p-6 custom-scrollbar">
        {#if loading}
            <div class="flex items-center justify-center h-full">
                <div
                    class="animate-spin rounded-full h-8 w-8 border-b-2 border-brand-primary"
                ></div>
            </div>
        {:else if courses.length === 0}
            <div
                class="flex flex-col items-center justify-center h-full text-center"
            >
                <div
                    class="w-20 h-20 bg-bg-accent rounded-full flex items-center justify-center text-text-muted mb-4"
                >
                    <svg
                        xmlns="http://www.w3.org/2000/svg"
                        width="40"
                        height="40"
                        viewBox="0 0 24 24"
                        fill="none"
                        stroke="currentColor"
                        stroke-width="2"
                        stroke-linecap="round"
                        stroke-linejoin="round"
                        ><path
                            d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H20v20H6.5a2.5 2.5 0 0 1-2.5-2.5Z"
                        /><path
                            d="M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2Z"
                        /><path d="M8 6h10" /></svg
                    >
                </div>
                <h2 class="text-lg font-medium mb-2">No courses found</h2>
                <button
                    onclick={() => goto("/explorer")}
                    class="px-6 py-2 bg-brand-primary hover:bg-brand-primary-hover text-text-inverse rounded-lg font-medium transition-colors"
                >
                    Explore Folders
                </button>
            </div>
        {:else}
            <div class="max-w-4xl mx-auto space-y-3">
                {#each courses as course}
                    <div class="relative group">
                        <button
                            onclick={() => openCourse(course.path)}
                            class="w-full flex flex-col p-4 rounded-xl border border-border-main bg-bg-surface hover:border-brand-primary hover:bg-brand-surface transition-all text-left shadow-sm"
                        >
                            <div
                                class="flex items-center justify-between mb-3 w-full"
                            >
                                <h3
                                    class="font-bold text-sm text-text-main group-hover:text-brand-primary transition-colors pr-10"
                                >
                                    {course.name}
                                </h3>
                            </div>

                            <div class="flex items-center gap-4 w-full mt-auto">
                                <div
                                    class="flex-1 h-1.5 bg-bg-accent rounded-full overflow-hidden"
                                >
                                    <div
                                        class="h-full bg-brand-primary transition-all duration-500"
                                        style="width: {course.progress}%"
                                    ></div>
                                </div>
                                <span
                                    class="text-[10px] font-bold text-text-muted tabular-nums"
                                >
                                    {course.progress}%
                                </span>
                            </div>
                        </button>

                        <button
                            onclick={(e) => removeCourse(course.path)}
                            class="absolute top-4 right-4 p-1.5 text-text-muted hover:text-brand-error opacity-0 group-hover:opacity-100 transition-all rounded-md hover:bg-brand-error-surface z-20"
                            title="Remove Course"
                        >
                            <svg
                                xmlns="http://www.w3.org/2000/svg"
                                width="16"
                                height="16"
                                viewBox="0 0 24 24"
                                fill="none"
                                stroke="currentColor"
                                stroke-width="2"
                                stroke-linecap="round"
                                stroke-linejoin="round"
                                ><path d="M3 6h18" /><path
                                    d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"
                                /><path
                                    d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"
                                /><line x1="10" x2="10" y1="11" y2="17" /><line
                                    x1="14"
                                    x2="14"
                                    y1="11"
                                    y2="17"
                                /></svg
                            >
                        </button>
                    </div>
                {/each}
            </div>
        {/if}
    </main>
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
