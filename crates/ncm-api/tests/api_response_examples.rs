use serde::de::DeserializeOwned;
use serde_json::Value;

const ALBUM: &str = include_str!("../../../docs/api/album.md");
const ARTIST: &str = include_str!("../../../docs/api/artist.md");
const BROADCAST: &str = include_str!("../../../docs/api/broadcast.md");
const DJ: &str = include_str!("../../../docs/api/dj.md");
const LYRIC: &str = include_str!("../../../docs/api/lyric.md");
const PERSONALIZED: &str = include_str!("../../../docs/api/personalized.md");
const PLAYLIST: &str = include_str!("../../../docs/api/playlist.md");
const TOP: &str = include_str!("../../../docs/api/top.md");

#[derive(Clone, Copy)]
enum Payload {
    Root,
    Data,
}

fn decode_example<T: DeserializeOwned>(document: &str, api: &str, payload: Payload) {
    let normalized = document.replace("\r\n", "\n");
    let heading = format!("## `{api}`");
    let start = normalized
        .find(&heading)
        .unwrap_or_else(|| panic!("missing API section {api}"));
    let section = &normalized[start + heading.len()..];
    let section_end = section.find("\n## `").unwrap_or(section.len());
    let section = &section[..section_end];
    let fence = section
        .find("```json")
        .unwrap_or_else(|| panic!("missing JSON example for {api}"));
    let json_start = section[fence + "```json".len()..]
        .find('\n')
        .map(|offset| fence + "```json".len() + offset + 1)
        .unwrap();
    let json_end = section[json_start..]
        .find("\n```")
        .map(|offset| json_start + offset)
        .unwrap();
    let response: Value = serde_json::from_str(&section[json_start..json_end])
        .unwrap_or_else(|error| panic!("invalid JSON example for {api}: {error}"));
    let payload = match payload {
        Payload::Root => response,
        Payload::Data => response
            .get("data")
            .unwrap_or_else(|| panic!("missing data payload for {api}"))
            .clone(),
    };
    let _: T = serde_json::from_value(payload)
        .unwrap_or_else(|error| panic!("response example for {api}: {error}"));
}

#[test]
fn documented_response_examples_decode_into_generated_types() {
    decode_example::<ncm_api::AlbumDynamicInfo>(ALBUM, "album.detail.dynamic()", Payload::Root);
    decode_example::<Vec<ncm_api::Privilege>>(ALBUM, "album.privilege()", Payload::Data);
    decode_example::<ncm_api::AlbumReleasesData>(ALBUM, "album.newest()", Payload::Root);
    decode_example::<ncm_api::AlbumReleasesData>(ALBUM, "album.new()", Payload::Root);
    decode_example::<ncm_api::AlbumProductsData>(ALBUM, "album.list()", Payload::Root);
    decode_example::<ncm_api::AlbumStyleProductsData>(ALBUM, "album.list.style()", Payload::Root);

    decode_example::<ncm_api::ArtistProfileData>(ARTIST, "artist.detail()", Payload::Data);
    decode_example::<ncm_api::ArtistDynamicInfo>(ARTIST, "artist.detail.dynamic()", Payload::Root);
    decode_example::<ncm_api::ArtistSongsData>(ARTIST, "artist.top.song()", Payload::Root);
    decode_example::<ncm_api::ArtistFollowInfo>(ARTIST, "artist.follow.count()", Payload::Data);
    decode_example::<ncm_api::ArtistSongsData>(ARTIST, "artist.songs()", Payload::Root);
    decode_example::<ncm_api::ArtistDescriptionData>(ARTIST, "artist.desc()", Payload::Root);
    decode_example::<ncm_api::ArtistMvData>(ARTIST, "artist.mv()", Payload::Root);

    decode_example::<Vec<ncm_api::DjBannerItem>>(DJ, "dj.banner()", Payload::Data);
    decode_example::<Vec<ncm_api::DjCategory>>(DJ, "dj.category.excludehot()", Payload::Data);
    decode_example::<Vec<ncm_api::DjCategoryRecommendation>>(
        DJ,
        "dj.category.recommend()",
        Payload::Data,
    );
    decode_example::<ncm_api::DjCategoryListData>(DJ, "dj.catelist()", Payload::Root);
    decode_example::<ncm_api::DjRadioDetail>(DJ, "dj.detail()", Payload::Data);
    decode_example::<ncm_api::DjRadiosData>(DJ, "dj.hot()", Payload::Root);
    decode_example::<ncm_api::DjProgramListData>(DJ, "dj.program()", Payload::Root);
    decode_example::<ncm_api::DjProgramToplistData>(DJ, "dj.program.toplist()", Payload::Root);
    decode_example::<ncm_api::DjProgramToplistPage>(
        DJ,
        "dj.program.toplist.hours()",
        Payload::Data,
    );
    decode_example::<ncm_api::DjRadiosData>(DJ, "dj.radio.hot()", Payload::Root);
    decode_example::<ncm_api::DjRadiosData>(DJ, "dj.recommend.type()", Payload::Root);
    decode_example::<ncm_api::DjHostToplistData>(DJ, "dj.toplist.hours()", Payload::Data);
    decode_example::<ncm_api::DjHostToplistData>(DJ, "dj.toplist.newcomer()", Payload::Data);
    decode_example::<ncm_api::DjPayToplistData>(DJ, "dj.toplist.pay()", Payload::Data);
    decode_example::<ncm_api::DjHostToplistData>(DJ, "dj.toplist.popular()", Payload::Data);

    decode_example::<ncm_api::PersonalizedPlaylistData>(
        PERSONALIZED,
        "personalized.get()",
        Payload::Root,
    );
    decode_example::<ncm_api::PersonalizedDjProgramData>(
        PERSONALIZED,
        "personalized.djprogram()",
        Payload::Root,
    );
    decode_example::<ncm_api::PersonalizedMvData>(PERSONALIZED, "personalized.mv()", Payload::Root);
    decode_example::<ncm_api::PersonalizedNewSongData>(
        PERSONALIZED,
        "personalized.newsong()",
        Payload::Root,
    );
    decode_example::<ncm_api::PrivateContentData>(
        PERSONALIZED,
        "personalized.privatecontent()",
        Payload::Root,
    );
    decode_example::<ncm_api::PrivateContentListData>(
        PERSONALIZED,
        "personalized.privatecontent.list()",
        Payload::Root,
    );

    decode_example::<ncm_api::TopArtistsData>(TOP, "top.artists()", Payload::Root);
    decode_example::<ncm_api::TopMvData>(TOP, "top.mv()", Payload::Root);
    decode_example::<Vec<ncm_api::Song>>(TOP, "top.song()", Payload::Data);
    decode_example::<ncm_api::TopPlaylistsData>(TOP, "top.playlist.highquality()", Payload::Root);

    decode_example::<ncm_api::PlaylistCategoryListData>(
        PLAYLIST,
        "playlist.category.list()",
        Payload::Root,
    );
    decode_example::<ncm_api::PlaylistDynamicInfo>(
        PLAYLIST,
        "playlist.detail.dynamic()",
        Payload::Root,
    );
    decode_example::<ncm_api::PlaylistRecommendationsData>(
        PLAYLIST,
        "playlist.detail.rcmd.get()",
        Payload::Data,
    );
    decode_example::<ncm_api::PlaylistHighQualityTagsData>(
        PLAYLIST,
        "playlist.highquality.tags()",
        Payload::Root,
    );

    decode_example::<ncm_api::LyricData>(LYRIC, "lyric.get()", Payload::Root);
    decode_example::<ncm_api::LyricData>(LYRIC, "lyric.new()", Payload::Root);

    decode_example::<ncm_api::BroadcastCategoryRegionData>(
        BROADCAST,
        "broadcast.category.region.get()",
        Payload::Data,
    );
    decode_example::<ncm_api::BroadcastChannelInfoData>(
        BROADCAST,
        "broadcast.channel.currentinfo()",
        Payload::Data,
    );
    decode_example::<ncm_api::BroadcastChannelListData>(
        BROADCAST,
        "broadcast.channel.list()",
        Payload::Data,
    );
}
