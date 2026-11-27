export interface PlaySoundRequest {
  soundId: string;
  channel: string;
  volume?: number;
  loop?: boolean;
}

export interface AudioBackend {
  play: (request: PlaySoundRequest, effectiveVolume: number) => void;
  stopAll?: () => void;
}

export interface ChannelConfig {
  volume?: number;
  muted?: boolean;
}

export class AudioMixer {
  private masterVolume = 1;
  private masterMuted = false;
  private channels = new Map<string, { volume: number; muted: boolean }>();
  private backend: AudioBackend | null = null;

  constructor(backend?: AudioBackend) {
    this.backend = backend ?? null;
    this.createChannel("master", { volume: 1, muted: false });
    this.createChannel("sfx", { volume: 1, muted: false });
    this.createChannel("music", { volume: 0.8, muted: false });
  }

  public setBackend(backend: AudioBackend | null): void {
    this.backend = backend;
  }

  public createChannel(name: string, config: ChannelConfig = {}): void {
    this.channels.set(name, {
      volume: Math.max(0, Math.min(1, config.volume ?? 1)),
      muted: config.muted ?? false,
    });
  }

  public setMasterVolume(volume: number): void {
    this.masterVolume = Math.max(0, Math.min(1, volume));
  }

  public getMasterVolume(): number {
    return this.masterVolume;
  }

  public setMasterMuted(muted: boolean): void {
    this.masterMuted = muted;
  }

  public isMasterMuted(): boolean {
    return this.masterMuted;
  }

  public setChannelVolume(channel: string, volume: number): void {
    const ch = this.channels.get(channel);
    if (!ch) return;
    ch.volume = Math.max(0, Math.min(1, volume));
  }

  public setChannelMuted(channel: string, muted: boolean): void {
    const ch = this.channels.get(channel);
    if (!ch) return;
    ch.muted = muted;
  }

  public getEffectiveVolume(channel: string, localVolume = 1): number {
    if (this.masterMuted) return 0;
    const ch = this.channels.get(channel);
    if (!ch || ch.muted) return 0;

    const clampedLocal = Math.max(0, Math.min(1, localVolume));
    return this.masterVolume * ch.volume * clampedLocal;
  }

  public play(request: PlaySoundRequest): void {
    if (!this.backend) return;
    const effective = this.getEffectiveVolume(
      request.channel,
      request.volume ?? 1
    );
    this.backend.play(request, effective);
  }

  public stopAll(): void {
    this.backend?.stopAll?.();
  }
}
