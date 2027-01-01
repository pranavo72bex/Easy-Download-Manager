// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::*;

const PAGE: &str = "https://site.example/watch/42";

#[test]
fn json_ld_names_the_video_first() {
    let html = r#"<html><head><title>Site</title>
        <script type="application/ld+json">{"@context":"https://schema.org","@type":"VideoObject","name":"A talk","contentUrl":"https://cdn.example/talk.mp4"}</script>
        <meta property="og:video" content="https://cdn.example/other.mp4"></head></html>"#;
    let found = find(html, PAGE).expect("found");
    assert_eq!(found.media, "https://cdn.example/talk.mp4");
    assert_eq!(found.title.as_deref(), Some("A talk"));
    assert_eq!(file_name(&found), "A talk.mp4");
}

#[test]
fn open_graph_names_a_file_but_not_a_players_page() {
    let file = r#"<meta property="og:title" content="Clip &amp; more"><meta property="og:video:secure_url" content="https://cdn.example/c.mp4?sig=1&amp;x=2">"#;
    let found = find(file, PAGE).expect("found");
    assert_eq!(found.media, "https://cdn.example/c.mp4?sig=1&x=2");
    assert_eq!(found.title.as_deref(), Some("Clip & more"));
    let player = r#"<meta property="og:video" content="https://site.example/embed/42">"#;
    assert_eq!(find(player, PAGE), None);
    let typed = r#"<meta property="og:video" content="https://cdn.example/play/42"><meta property="og:video:type" content="video/mp4">"#;
    assert_eq!(
        find(typed, PAGE).map(|f| f.media),
        Some("https://cdn.example/play/42".to_string())
    );
}

#[test]
fn a_video_tag_and_its_sources_are_read_relative_to_the_page() {
    let html = r#"<video controls><source src="/media/clip.webm" type="video/webm"></video>"#;
    assert_eq!(
        find(html, PAGE).map(|f| f.media),
        Some("https://site.example/media/clip.webm".to_string())
    );
    let direct = r#"<video src="https://cdn.example/v.mp4" autoplay></video>"#;
    assert_eq!(
        find(direct, PAGE).map(|f| f.media),
        Some("https://cdn.example/v.mp4".to_string())
    );
    assert_eq!(
        find(r#"<video src="blob:https://site/1"></video>"#, PAGE),
        None
    );
}

#[test]
fn a_players_data_in_a_script_is_read_with_its_caption() {
    // As a short-video site's page holds it: escaped slashes, a caption under "desc".
    let html = r#"<title>Site - Make Your Day</title><script id="data" type="application/json">{"nav":{"title":"Company"},"item":{"id":"77","desc":"A cat  on a skateboard","video":{"playAddr":"https://v16.cdn.example/video/abc?a=1&b=2"}}}</script>"#;
    let found = find(html, PAGE).expect("found");
    assert_eq!(found.media, "https://v16.cdn.example/video/abc?a=1&b=2");
    assert_eq!(found.title.as_deref(), Some("A cat on a skateboard"));
    assert_eq!(file_name(&found), "A cat on a skateboard.mp4");
}

#[test]
fn a_quoted_media_address_is_the_last_resort() {
    let html = r#"<script>var player = setup({file: "https://cdn.example/hls/master.m3u8"});</script><title>News clip</title>"#;
    let found = find(html, PAGE).expect("found");
    assert_eq!(found.media, "https://cdn.example/hls/master.m3u8");
    assert_eq!(file_name(&found), "News clip.mp4");
}

#[test]
fn a_page_with_no_media_names_none() {
    assert_eq!(
        find("<html><title>Just text</title><p>hello</p></html>", PAGE),
        None
    );
    assert_eq!(
        find(r#"<a href="https://site.example/page.html">x</a>"#, PAGE),
        None
    );
    // Not a web address.
    assert_eq!(find(r#"{"playAddr":"javascript:alert(1)"}"#, PAGE), None);
}

#[test]
fn a_long_title_is_cut_and_marks_a_file_system_refuses_are_left_out() {
    let found = Found {
        media: "https://cdn.example/a.mp3".into(),
        title: Some(format!("{}/a:b*c?\nnext", "x".repeat(200))),
    };
    let name = file_name(&found);
    assert!(name.ends_with(".mp3"), "{name}");
    assert!(!name.contains(['/', ':', '*', '?', '\n']), "{name}");
    assert!(name.chars().count() <= 104, "{name}");
}

#[test]
fn the_cookies_set_make_a_cookie_header() {
    let mut headers = reqwest::header::HeaderMap::new();
    headers.append(
        reqwest::header::SET_COOKIE,
        "token=abc; Path=/; Secure".parse().unwrap(),
    );
    headers.append(
        reqwest::header::SET_COOKIE,
        "id=1%7Cx; Max-Age=1".parse().unwrap(),
    );
    assert_eq!(cookies_set(&headers), "token=abc; id=1%7Cx");
}

/// Another site's card from its Open Graph tags: title, site, length and the
/// picture made absolute; none without a title.
#[test]
fn a_pages_card_is_read_from_its_open_graph_tags() {
    let html = r#"<html><head>
        <meta property="og:title" content="Big Buck Bunny">
        <meta property="og:site_name" content="Blender Studio">
        <meta property="og:video:duration" content="596">
        <meta property="og:image" content="/thumbs/bbb.jpg">
        </head></html>"#;
    let card = super::card_of(html, "https://studio.example/films/bbb").expect("a card");
    assert_eq!(card.title, "Big Buck Bunny");
    assert_eq!(card.site, "Blender Studio");
    assert_eq!(card.seconds, Some(596));
    assert_eq!(
        card.thumbnail.as_deref(),
        Some("https://studio.example/thumbs/bbb.jpg")
    );
    let bare = r#"<meta property="og:title" content="Sintel">"#;
    assert_eq!(
        super::card_of(bare, "https://www.films.example/s")
            .unwrap()
            .site,
        "films.example"
    );
    assert!(super::card_of("<p>nothing</p>", "https://x.example/").is_none());
}

#[test]
fn a_players_listed_sources_give_the_highest_bit_rate() {
    let html = r#"<meta property="og:title" content="A post"><script type="application/ld+json">{"@type":"VideoObject","contentUrl":"https://cdn.example/640?e=1"}</script><video class="v" data-sources="[{&quot;src&quot;:&quot;https://cdn.example/640?e=1&amp;t=a&quot;,&quot;type&quot;:&quot;video/mp4&quot;,&quot;data-bitrate&quot;:125498},{&quot;src&quot;:&quot;https://cdn.example/720?e=1&amp;t=b&quot;,&quot;type&quot;:&quot;video/mp4&quot;,&quot;data-bitrate&quot;:142650},{&quot;src&quot;:&quot;https://cdn.example/360?e=1&quot;,&quot;type&quot;:&quot;video/mp4&quot;,&quot;data-bitrate&quot;:58062}]"></video>"#;
    let found = find(html, PAGE).expect("found");
    assert_eq!(found.media, "https://cdn.example/720?e=1&t=b");
    assert_eq!(found.title.as_deref(), Some("A post"));
    // A list that cannot be read leaves the page's other ways.
    let broken = html.replace("[{&quot;", "[&quot;");
    assert_eq!(
        find(&broken, PAGE).map(|f| f.media),
        Some("https://cdn.example/640?e=1".to_string())
    );
}

#[test]
fn a_players_sources_in_the_pages_scripts_give_the_tallest_file() {
    let html = r#"<title>A post</title><script>window.d = [ '1:{"sources":"none"}\n2:{"playlist":[{"sources":[{"src":"https://cdn.example/list?e=1","type":"application/x-mpegURL"},{"src":"https://cdn.example/mp4-720p-30fp/0/1?e=1&t=b","type":"video/mp4"},{"src":"https://cdn.example/mp4-640p-30fp/0/1?e=1&t=a","type":"video/mp4"}],"duration":37}]}\n' ];</script>"#;
    assert_eq!(
        find(html, PAGE).map(|f| f.media),
        Some("https://cdn.example/mp4-720p-30fp/0/1?e=1&t=b".to_string())
    );
    // What the page publishes for itself stands before a list that may be another clip's.
    let published =
        format!(r#"<meta property="og:video" content="https://cdn.example/own.mp4">{html}"#);
    assert_eq!(
        find(&published, PAGE).map(|f| f.media),
        Some("https://cdn.example/own.mp4".to_string())
    );
}

#[test]
fn a_list_that_is_another_clips_does_not_replace_the_pages_own_video() {
    let listed = r#"<video data-sources="[{&quot;src&quot;:&quot;https://cdn.example/ad?e=1&quot;,&quot;type&quot;:&quot;video/mp4&quot;,&quot;data-bitrate&quot;:9}]"></video>"#;
    let named = r#"<script type="application/ld+json">{"@type":"VideoObject","contentUrl":"https://cdn.example/main?e=2"}</script>"#;
    let media = |html: &str| find(html, PAGE).map(|f| f.media);
    assert_eq!(
        media(&format!("{listed}{named}")).as_deref(),
        Some("https://cdn.example/main?e=2")
    );
    // The page's own list is still found behind it.
    let own = listed.replace("/ad?e=1", "/main?e=1");
    assert_eq!(
        media(&format!("{listed}{named}{own}")).as_deref(),
        Some("https://cdn.example/main?e=1")
    );
    // Open Graph's file is held to the same.
    let shared = r#"<meta property="og:video" content="https://cdn.example/main.mp4">"#;
    assert_eq!(
        media(&format!("{shared}{listed}")).as_deref(),
        Some("https://cdn.example/main.mp4")
    );
    // In the scripts, a file the player names stands before any list.
    let script = r#"<script>{"sources":[{"src":"https://cdn.example/ad","type":"video/mp4"}],"playAddr":"https://cdn.example/main"}</script>"#;
    assert_eq!(media(script).as_deref(), Some("https://cdn.example/main"));
}

#[test]
fn an_empty_address_in_a_list_is_passed_over() {
    let html = r#"<script>{"sources":[{"src":" ","type":"video/mp4","data-bitrate":9},{"src":"https://cdn.example/a","type":"video/mp4","data-bitrate":1}]}</script>"#;
    assert_eq!(
        find(html, PAGE).map(|f| f.media).as_deref(),
        Some("https://cdn.example/a")
    );
}

#[test]
fn a_listed_file_is_named_by_the_caption_beside_it() {
    let html = r#"<script>{"menu":{"title":"Company"},"item":{"desc":"A cat on a skateboard","sources":[{"src":"https://cdn.example/a","type":"video/mp4"}]}}</script>"#;
    assert_eq!(
        find(html, PAGE).and_then(|f| f.title).as_deref(),
        Some("A cat on a skateboard")
    );
}
