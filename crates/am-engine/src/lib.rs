//! `am-engine` — render loop, preview cache, frame server, playback engine.
//!
//! Provides the runtime that sits between the editor UI and the renderer:
//! - [`cache::PreviewCache`] — bounded LRU frame cache keyed by `(scene_hash, time, size)`
//! - [`loop_runner::RenderLoop`] — fixed-timestep deferred render loop with coalescing
//! - [`frame_server::FrameServer`] — request/response frame rendering used by MCP + UI
//! - [`playback::Playback`] — timeline clock with play/pause/seek/loop
//! - [`audio::AudioMixer`] — scene audio mixing (feature `audio`)
//! - [`export::ExportQueue`] — background export jobs with progress/cancel
//! - [`asset_pipeline::AssetPipeline`] — font/effect/media discovery and change detection
//! - [`timeline::Timeline`] — keyframe timeline utilities and frame snapping
//! - [`render_graph::RenderGraph`] — DAG scheduling for multi-pass compositing

pub mod asset_pipeline;
pub mod audio;
pub mod audio_chorus;
pub mod audio_compressor_mb;
pub mod audio_dsp;
pub mod audio_eq_presets;
pub mod audio_fft;
pub mod audio_fx;
pub mod audio_limiter;
pub mod audio_meters;
pub mod audio_mixdown;
pub mod audio_pan;
pub mod audio_pitch;
pub mod audio_resample;
pub mod audio_reverb;
pub mod audio_spatial;
pub mod audio_synth;
pub mod cache;
pub mod codec_probe;
pub mod color_pipeline;
pub mod compositor;
pub mod export;
pub mod export_manifest;
pub mod export_plan;
pub mod export_preset;
pub mod export_presets_v2;
pub mod export_queue_v2;
pub mod export_report;
pub mod frame_blend;
pub mod frame_diff;
pub mod frame_ring;
pub mod frame_server;
pub mod job_scheduler;
pub mod keyframe_ops;
pub mod loop_runner;
pub mod media_index;
pub mod media_proxy;
pub mod muxer_config;
pub mod pass_scheduler;
pub mod playback;
pub mod project_autosave;
pub mod proxy_planner;
pub mod render_budget;
pub mod render_graph;
pub mod render_metrics;
pub mod render_tile;
pub mod scene_cache;
pub mod scene_pool;
pub mod thumb_strip;
pub mod thumbnail_cache;
pub mod timecode;
pub mod timeline;
pub mod timeline_zoom;
pub mod track_actions;
pub mod video_timeline;
pub mod waveform;
pub mod waveform_dsp;

pub use asset_pipeline::{AssetChanges, AssetEntry, AssetKind, AssetPipeline};
pub use audio_fx::{apply_effect, db_to_linear, AudioEffect, AudioFxRack};
pub use cache::{PreviewCache, PreviewKey};
pub use compositor::{apply_alpha_mask, blend_pixel, composite_buffer, SoftBlend};
pub use export::{ExportJob, ExportJobStatus as ExportStatus, ExportQueue};
pub use export_plan::ExportPlan;
pub use export_preset::{ExportCodec, ExportPreset, ExportQuality};
pub use frame_server::{FrameRequest, FrameResponse, FrameServer};
pub use loop_runner::{RenderLoop, RenderLoopStats};
pub use media_proxy::{ProxyEntry, ProxyIndex, ProxyTier};
pub use playback::{Playback, PlaybackState};
pub use render_graph::{PassId, PassKind, RenderGraph, RenderGraphError, RenderPass};
pub use timeline::{Easing, Keyframe, KeyframeTrack, Timeline};
pub use track_actions::{close_gaps, ripple_delete, snap_clips_to_grid, TrackClip};
pub use waveform::{compute_waveform, detect_onsets, WaveformBucket};

/// Default preview cache budget in bytes (64 MiB).
pub const DEFAULT_CACHE_BUDGET_BYTES: usize = 64 * 1024 * 1024;
