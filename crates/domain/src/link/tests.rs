// SPDX-FileCopyrightText: Johan Lager
// SPDX-License-Identifier: GPL-3.0-only

use super::*;

mod parse_https_url {
    use super::*;

    #[test]
    fn uppercase_host_returns_lowercase_canonical_url() {
        let url = parse_https_url("https://WWW.NexusMods.com/x").unwrap();

        assert_eq!(url.as_str(), "https://www.nexusmods.com/x");
    }

    #[test]
    fn relative_url_is_invalid() {
        assert_eq!(
            parse_https_url("github.com/x"),
            Err(LinkProblem::NotAValidUrl)
        );
    }

    #[test]
    fn http_is_invalid() {
        assert_eq!(
            parse_https_url("http://github.com/x"),
            Err(LinkProblem::NotHttps)
        );
    }

    #[test]
    fn double_slash_in_path_is_invalid() {
        assert_eq!(
            parse_https_url("https://github.com/fornkatt/renodx//renodx-control.addon64"),
            Err(LinkProblem::HasDoubleSlashInPath)
        );
    }

    #[test]
    fn ip_address_is_invalid() {
        assert_eq!(
            parse_https_url("https://127.0.0.1/x"),
            Err(LinkProblem::InvalidHost)
        );
    }

    #[test]
    fn credentials_are_invalid() {
        assert_eq!(
            parse_https_url("https://user:secret@github.com/x"),
            Err(LinkProblem::HasCredentialsOrPort)
        );
    }
}

mod nexus_mods_url {
    use super::*;

    #[test]
    fn mod_page_with_query_is_valid() {
        let url = NexusModsUrl::parse("https://www.nexusmods.com/avowed/mods/101?tab=description")
            .unwrap();

        assert_eq!(
            url.as_str(),
            "https://www.nexusmods.com/avowed/mods/101?tab=description"
        );
    }

    #[test]
    fn other_host_is_invalid() {
        assert_eq!(
            NexusModsUrl::parse("https://gamebanana.com/mods/680225"),
            Err(LinkProblem::WrongHost)
        );
    }
}

mod game_banana_url {
    use super::*;

    #[test]
    fn mod_page_is_valid() {
        let result = GameBananaUrl::parse("https://gamebanana.com/mods/680225");

        assert!(result.is_ok(), "{result:?}");
    }

    #[test]
    fn other_host_is_invalid() {
        assert_eq!(
            GameBananaUrl::parse("https://www.nexusmods.com/avowed/mods/101"),
            Err(LinkProblem::WrongHost)
        );
    }
}

mod discord_url {
    use super::*;

    #[test]
    fn invite_short_link_is_valid() {
        let result = DiscordUrl::parse("https://discord.gg/renodx");

        assert!(result.is_ok(), "{result:?}");
    }

    #[test]
    fn other_host_is_invalid() {
        assert_eq!(
            DiscordUrl::parse("https://www.nexusmods.com/avowed/mod/101"),
            Err(LinkProblem::WrongHost)
        );
    }
}

mod discussion_url {
    use super::*;

    #[test]
    fn discussion_with_trailing_slash_is_valid() {
        let result = DiscussionUrl::parse("https://github.com/clshortfuse/renodx/discussions/490/");

        assert!(result.is_ok(), "{result:?}");
    }

    #[test]
    fn issue_link_is_invalid() {
        assert_eq!(
            DiscussionUrl::parse("https://github.com/clshortfuse/renodx/issues/490"),
            Err(LinkProblem::WrongPath)
        );
    }
}
