import { invoke } from "@tauri-apps/api/core";

export interface Config {
    workspace_root: string | null;
    library_folders: string[];
    volume: number;
    subtitle_font_size: number;
    subtitle_bg_opacity: number;
    watched_videos: string[];
}

class ConfigService {
    config = $state<Config>({
        workspace_root: null,
        library_folders: [],
        volume: 0.7,
        subtitle_font_size: 100,
        subtitle_bg_opacity: 0.5,
        watched_videos: []
    });

    async load() {
        try {
            const loaded = await invoke<Config>("get_config");
            this.config = {
                ...this.config,
                ...loaded,
                watched_videos: loaded.watched_videos || []
            };
        } catch (e) {
            console.error("Failed to load config", e);
        }
    }

    async save() {
        try {
            const configData = $state.snapshot(this.config);
            await invoke("save_config", { config: configData });
        } catch (e) {
            console.error("Failed to save config", e);
        }
    }

    async updateVolume(val: number) {
        this.config.volume = val;
        await this.save();
    }

    async updateSubtitleSettings(size: number, opacity: number) {
        this.config.subtitle_font_size = size;
        this.config.subtitle_bg_opacity = opacity;
        await this.save();
    }

    async toggleWatched(path: string) {
        if (this.config.watched_videos.includes(path)) {
            this.config.watched_videos = this.config.watched_videos.filter(p => p !== path);
        } else {
            this.config.watched_videos.push(path);
        }
        await this.save();
    }

    async removeLibraryFolder(path: string) {
        this.config.library_folders = this.config.library_folders.filter(p => p !== path);
        await this.save();
    }

    async addLibraryFolder(path: string) {
        if (!this.config.library_folders.includes(path)) {
            this.config.library_folders.push(path);
            await this.save();
        }
    }
}

export const configService = new ConfigService();
