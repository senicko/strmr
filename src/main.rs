mod db;

use anyhow::Result;
use std::env;
use std::{fs, process::Command};
use warp::Filter;

fn convert_to_hls_vod(input: &str) -> Result<()> {
    #[rustfmt::skip]
    let status = Command::new("ffmpeg").args([
        "-i", input,

        // Take first video stream and split it into 3 labelled v1,v2,v3
        "-filter_complex",
            "[0:v]split=3[v1][v2][v3];
            [v1]scale=w=1920:h=1080[v1out];
            [v2]scale=w=1280:h=720[v2out];
            [v3]scale=w=854:h=480[v3out]",

        // Encode video into h264
        "-map", "[v1out]", "-c:v:0", "libx264", "-b:v:0", "5000k", "-maxrate:v:0", "5350k", "-bufsize:v:0", "7500k",
        "-map", "[v2out]", "-c:v:1", "libx264", "-b:v:1", "2800k", "-maxrate:v:1", "2996k", "-bufsize:v:1", "7500k",
        "-map", "[v3out]", "-c:v:2", "libx264", "-b:v:2", "1400k", "-maxrate:v:2", "1498k", "-bufsize:v:2", "7500k",

        // Encode audio to aac
        "-map", "a:0", "-c:a", "aac", "-b:a:0", "192k", "-ac", "2",
        "-map", "a:0", "-c:a", "aac", "-b:a:1", "128k", "-ac", "2",
        "-map", "a:0", "-c:a", "aac", "-b:a:2", "96k", "-ac", "2",

        // Set output to HLS
        "-f", "hls",
        "-hls_time", "10",                                  // Chop into 10 second long .ts segments
        "-hls_playlist_type", "vod",                        // Set playlist type to VOD (Video On Demand - it has defined beginning and end)
        "-hls_flags", "independent_segments",               // Ensure every segment starts with a keyframe.
        "-hls_segment_type", "mpegts",
        "-hls_segment_filename", "stream_%v/data%03d.ts",
        "-master_pl_name", "master.m3u8",

        // Pair video and audio streams together
        "-var_stream_map", "v:0,a:0 v:1,a:1 v:2,a:2",

        "stream_%v/playlist.m3u8"
    ]).status()?;

    if !status.success() {
        return Err(anyhow::anyhow!("FFmpeg process failed"));
    }

    Ok(())
}

mod handlers {
    use std::convert::Infallible;

    pub async fn hello_world() -> Result<impl warp::Reply, Infallible> {
        // String implements warp::Reply
        Ok("hello world")
    }
}

mod filters {
    use super::handlers;
    use warp::Filter;

    pub fn hello_world()
    -> impl Filter<Extract = (impl warp::Reply,), Error = warp::Rejection> + Clone {
        warp::path!("hello")
            .and(warp::get())
            .and_then(handlers::hello_world)
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    dotenvy::dotenv().ok();

    if env::var_os("RUST_LOG").is_none() {
        // Set `RUST_LOG=strmr=debug` to see debug logs.
        // this only shows access logs
        unsafe {
            env::set_var("RUST_LOG", "strmr=info,sqlx=warn");
        }
    }

    pretty_env_logger::init();

    let _pool = db::connect_and_migrate().await?;

    if !fs::exists("./output/master.m3u8")? {
        convert_to_hls_vod("./storage/bbb_sunflower_1080p_60fps_normal.mp4")?;
    }

    let api = filters::hello_world();
    let routes = api.with(warp::log("ffmpeg"));

    warp::serve(routes).run(([127, 0, 0, 1], 3030)).await;

    Ok(())
}
