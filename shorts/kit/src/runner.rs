use fframes::{EncoderOptions, MediaProvider, RenderOptions, Video, cli};
use fframes_skia_renderer::{
    SkiaFFramesRenderer, SkiaPipelineConcurrencyPolicy, SkiaPipelineConfig, vulkan::SkiaVulkanCtx,
};
use std::process::ExitCode;

/// The command line of a video: `render`, `preview`, `frame`, `strip`, `onion`, `inspect`,
/// `timeline`, `audio`, ... (`--help` lists them). Renders with Skia on the GPU (Vulkan);
/// `render` writes `out/<name>.mp4` unless `-o` says otherwise.
pub fn run<'a, 'media: 'a, V: Video + Send + Sync>(
    video: &'a V,
    media: &'media (dyn MediaProvider<'media> + 'media),
    name: &str,
) -> ExitCode {
    let gpu = match SkiaVulkanCtx::new(V::WIDTH, V::HEIGHT) {
        Ok(gpu) => gpu,
        Err(err) => {
            eprintln!("no Vulkan GPU context: {err}");
            return ExitCode::FAILURE;
        }
    };
    let backend = match SkiaFFramesRenderer::new_vulkan(
        &gpu,
        SkiaPipelineConfig {
            concurrency_policy: SkiaPipelineConcurrencyPolicy::MaxPerformance,
            ..Default::default()
        },
    ) {
        Ok(backend) => backend,
        Err(err) => {
            eprintln!("no Skia renderer: {err}");
            return ExitCode::FAILURE;
        }
    };
    if let Err(err) = std::fs::create_dir_all("out") {
        eprintln!("can not create out/: {err}");
    }

    cli::new(
        video,
        RenderOptions {
            media: Some(media),
            video_encoder_options: EncoderOptions {
                preferred_encoder: Some("libx264"),
                codec_params: Some(&[("crf", "20"), ("preset", "medium"), ("tune", "animation")]),
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .default_output(format!("out/{name}.mp4"))
    // Frame previews (frame, strip, onion) render with the same Skia backend.
    .backend(backend)
    // `preview` opens the real-time GPU player.
    .preview(fframes_native_player::cli_preview)
    .run()
}
