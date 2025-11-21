use std::path::PathBuf;

use clap::Parser;
use log::{debug, info};
use tokio::fs;
use transmission_client::Client;

mod config;
use config::Config;

#[derive(Parser)]
#[command(author = "Radical <Radiicall> <radical@radical.fun>")]
#[command(version)]
#[command(about = "Cleanup tool for transmission folders", long_about = None)]
struct Args {
    #[arg(short = 'c', long = "config", help = "Path to the config file")]
    config: PathBuf,
    #[arg(
        short = 'D',
        long = "dry-run",
        help = "Checks all paths without deleting any files",
        default_value_t = false
    )]
    dry_run: bool,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let args = Args::parse();

    if args.dry_run {
        info!("Running in dry run mode, nothing will be deleted");
    }

    let config = Config::load(args.config).await;

    let client = Client::new(config.general.url);
    client.set_authentication(config.authentication.map(|a| a.into()));

    let mut torrents = client
        .torrents(None)
        .await
        .expect("unable to fetch torrents from transmission");

    torrents.retain(|torrent| {
        let download_dir = PathBuf::from(&torrent.download_dir);
        config.general.directories.contains(&download_dir)
    });

    let torrents_iter = torrents
        .iter()
        .map(|torrent| PathBuf::from(torrent.download_dir.clone()).join(&torrent.name));

    let torrents: Vec<PathBuf> = torrents_iter
        .clone()
        .chain(torrents_iter.filter(|path| path.is_file()).map(|path| {
            let str = path.to_string_lossy().to_string();

            PathBuf::from(str + ".extracted.marker")
        }))
        .collect();

    debug!(
        "torrents in transmission with matching file path: {:?}",
        torrents
    );

    let mut to_be_deleted = Vec::new();

    for directory in config.general.directories {
        debug!("checking {}", directory.display());

        let mut items = fs::read_dir(directory)
            .await
            .expect("unable to read directory");

        while let Some(item) = items.next_entry().await.expect("unable to read directory") {
            let path = item.path();
            if !torrents.contains(&path) {
                debug!("adding {} to delete list", path.display());
                to_be_deleted.push(path);
            } else {
                debug!("skipping {}", path.display());
            }
        }
    }

    for item in to_be_deleted {
        info!("Deleting {}", item.display());

        if args.dry_run {
            continue;
        }

        if item.is_dir() {
            fs::remove_dir_all(item)
                .await
                .expect("unable to delete directory")
        } else {
            fs::remove_file(item).await.expect("unable to delete file")
        }
    }
}
