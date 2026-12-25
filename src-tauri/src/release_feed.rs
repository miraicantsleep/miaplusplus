//! The release feed both updaters read: the desktop one (`updates.rs`) and
//! Android's (`android_update.rs`).

use semver::Version;
use std::time::Duration;

// The public Atom feed avoids GitHub's 60 req/hr REST API limit on shared
// campus IPs. It also lists bare git tags and unpublished drafts, so each
// candidate tag's `latest.json` is probed and 404s are skipped as unpublished.
const RELEASE_FEED: &str = "https://github.com/miraicantsleep/miaplusplus/releases.atom";
pub const RELEASE_TAG: &str = "https://github.com/miraicantsleep/miaplusplus/releases/tag/";
pub const RELEASE_DOWNLOAD: &str =
    "https://github.com/miraicantsleep/miaplusplus/releases/download/";
pub const CHECK_ERROR: &str = "Could not check for updates.";
/// Probe enough recent tags to skip several consecutive platform-only releases.
pub const MAX_RELEASES_TO_PROBE: usize = 10;
const MAX_FEED_BYTES: usize = 512 * 1024;
/// The longest a whole update download may take. One cut off here starts
/// over, so it leaves time for the largest, the Linux AppImage of about
/// 86 MB, on a slow connection.
pub const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(30 * 60);
/// The longest a download may go without receiving anything, so a connection
/// that dropped still fails quickly.
pub const STALL_TIMEOUT: Duration = Duration::from_secs(60);

/// Release tags in the feed, newer than `current` and on its channel
/// (pre-release builds take pre-releases; stable builds only stable), newest first.
pub fn newer_releases(feed: &str, current: &Version) -> Vec<(Version, String)> {
    let mut releases: Vec<(Version, String)> = feed
        .split(RELEASE_TAG)
        .skip(1)
        .filter_map(|rest| {
            let tag = &rest[..rest.find('"')?];
            let version = Version::parse(tag.strip_prefix('v')?).ok()?;
            let allowed = version.cmp_precedence(current).is_gt()
                && (version.pre.is_empty() || !current.pre.is_empty());
            allowed.then(|| (version, tag.to_owned()))
        })
        .collect();
    releases.sort_by(|(left, _), (right, _)| right.cmp_precedence(left));
    releases.dedup_by(|a, b| a.1 == b.1);
    releases
}

/// `https://…/releases/download/<tag>/`, where a release's files live.
pub fn release_root(tag: &str) -> String {
    // SemVer tags can contain '+' in their build metadata, which GitHub encodes.
    format!("{RELEASE_DOWNLOAD}{}/", tag.replace('+', "%2B"))
}

/// Requests get 15 seconds; a download sets `DOWNLOAD_TIMEOUT` for itself.
pub fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .read_timeout(STALL_TIMEOUT)
        .user_agent(concat!("MIA++/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|_| CHECK_ERROR.into())
}

/// Reads at most `limit` bytes of a successful response.
pub async fn read_capped(mut response: reqwest::Response, limit: usize) -> Option<Vec<u8>> {
    if response
        .content_length()
        .is_some_and(|len| len > limit as u64)
    {
        return None;
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.ok()? {
        if bytes.len().saturating_add(chunk.len()) > limit {
            return None;
        }
        bytes.extend_from_slice(&chunk);
    }
    Some(bytes)
}

/// Newer releases on this build's channel, newest first.
pub async fn fetch_newer(
    client: &reqwest::Client,
    current: &Version,
) -> Result<Vec<(Version, String)>, String> {
    let response = client
        .get(RELEASE_FEED)
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|_| CHECK_ERROR)?;
    let bytes = read_capped(response, MAX_FEED_BYTES)
        .await
        .ok_or(CHECK_ERROR)?;
    let feed = String::from_utf8(bytes).map_err(|_| CHECK_ERROR)?;
    Ok(newer_releases(&feed, current))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed(tags: &[&str]) -> String {
        tags.iter()
            .map(|tag| {
                format!("<link rel=\"alternate\" type=\"text/html\" href=\"{RELEASE_TAG}{tag}\"/>")
            })
            .collect()
    }

    fn tags(feed: &str, current: &str) -> Vec<String> {
        newer_releases(feed, &Version::parse(current).unwrap())
            .into_iter()
            .map(|(_, tag)| tag)
            .collect()
    }

    #[test]
    fn lists_newer_releases_on_the_current_channel_newest_first() {
        let feed = feed(&[
            "v0.1.0-alpha.9",
            "v0.1.0-alpha.10",
            "v0.0.9",
            "vbackup",
            "v0.2.0",
        ]);
        assert_eq!(
            tags(&feed, "0.1.0-alpha.8"),
            ["v0.2.0", "v0.1.0-alpha.10", "v0.1.0-alpha.9"]
        );
        assert_eq!(tags(&feed, "0.0.8"), ["v0.2.0", "v0.0.9"]);
        assert!(tags(&feed, "0.2.0").is_empty());
    }

    #[test]
    fn release_files_live_under_the_encoded_tag() {
        assert_eq!(
            release_root("v0.2.0+build.1"),
            "https://github.com/miraicantsleep/miaplusplus/releases/download/v0.2.0%2Bbuild.1/"
        );
    }
}
