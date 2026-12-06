use serde::Deserialize;
use wrkgn_public_snapshot::Discovery;
use wrkgn_web::discovery::{
    DiscoveryIndex, Facet, Sort, State, index_facet, parse_landing, read_state,
};

fn project(id: i64, date: i64, comments: i64, text: &str) -> Discovery {
    Discovery {
        id,
        slug: format!("project-{id}"),
        name: Some(format!("Project {id}")),
        description: text.into(),
        problem: None,
        audience: None,
        builder_usernames: vec!["samplebuilder".into()],
        categories: vec![
            if id % 2 == 0 {
                "education"
            } else {
                "productivity"
            }
            .into(),
        ],
        audience_labels: vec!["researchers".into()],
        latest_shared_at: date,
        comment_count: comments,
        searchable_text: text.into(),
        sources: vec![if id % 2 == 0 { "show-hn" } else { "monthly" }.into()],
        shared_years: if id % 2 == 0 {
            vec![2020]
        } else {
            vec![2021, 2024]
        },
    }
}

#[derive(Deserialize)]
struct Case {
    name: String,
    input: String,
    status: Option<u16>,
    location: Option<String>,
}
#[derive(Deserialize)]
struct Cases {
    project_count: usize,
    cases: Vec<Case>,
}

#[test]
fn shared_canonical_url_cases() {
    let cases: Cases = serde_json::from_str(include_str!("fixtures/canonical-urls.json")).unwrap();
    let index = DiscoveryIndex::new(
        (1..=cases.project_count as i64)
            .map(|id| project(id, id, id % 3, "field notes café 🦀"))
            .collect(),
    );
    for case in cases.cases {
        let (path, query) = match case.input.split_once('?') {
            Some((p, q)) => (p, Some(q)),
            None => (case.input.as_str(), None),
        };
        let result = index.resolve(path, query);
        assert_eq!(
            result
                .redirect
                .as_ref()
                .map(|r| r.status)
                .or(result.not_found.then_some(404)),
            case.status,
            "{}",
            case.name
        );
        assert_eq!(
            result.redirect.as_ref().map(|r| r.location.as_str()),
            case.location.as_deref(),
            "{}",
            case.name
        );
    }
}

#[test]
fn matching_sorts_before_pagination_with_stable_ties() {
    let index = DiscoveryIndex::new(vec![
        project(3, 200, 2, "field notes"),
        project(2, 200, 2, "field notes"),
        project(1, 100, 1, "samplebuilder"),
        project(4, 50, 1, "other"),
    ]);
    let ids = |state: State| {
        index
            .page(&state)
            .indices
            .iter()
            .map(|&i| index.projects[i].id)
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(State::default()), [2, 3, 1, 4]);
    assert_eq!(
        ids(State {
            sort: Sort::DateAsc,
            ..State::default()
        }),
        [4, 1, 2, 3]
    );
    assert_eq!(
        ids(State {
            sort: Sort::CommentsAsc,
            ..State::default()
        }),
        [1, 4, 2, 3]
    );
    assert_eq!(
        ids(State {
            sort: Sort::CommentsDesc,
            ..State::default()
        }),
        [2, 3, 1, 4]
    );
    assert_eq!(
        ids(State {
            q: "SAMPLEBUILDER".into(),
            ..State::default()
        }),
        [1]
    );
    assert_eq!(
        ids(State {
            category: vec!["education".into(), "productivity".into()],
            ..State::default()
        }),
        [2, 3, 1, 4]
    );
    assert_eq!(
        ids(State {
            category: vec!["education".into()],
            audience: vec!["missing".into()],
            ..State::default()
        }),
        Vec::<i64>::new()
    );
    let large = DiscoveryIndex::new((1..=65).map(|id| project(id, id, 0, "field")).collect());
    let second = large.page(&State {
        page: 2,
        ..State::default()
    });
    assert_eq!(
        (second.total, second.pages, second.indices.len()),
        (65, 3, 30)
    );
    assert_eq!(large.projects[second.indices[0]].id, 35);
}

#[test]
fn unicode_and_short_substrings_match_default_case_mapping() {
    let index = DiscoveryIndex::new(vec![project(1, 1, 0, "CAFÉ ΣΟΣ İ 🦀")]);
    for q in ["c", "ca", "café", "σος", "i", "i\u{307}", "🦀"] {
        assert_eq!(
            index
                .page(&State {
                    q: q.into(),
                    ..State::default()
                })
                .total,
            1,
            "{q}"
        );
    }
    assert_eq!(
        index
            .page(&State {
                q: "cafe".into(),
                ..State::default()
            })
            .total,
        0
    );
    assert_eq!(
        read_state("/", Some("q=%EF%BB%BFfield%EF%BB%BF")).q,
        "field"
    );
    assert_eq!(
        read_state("/", Some("q=%C2%85field%C2%85")).q,
        "\u{85}field\u{85}"
    );
}

#[test]
fn empty_index_has_one_empty_page_and_redirects_later_pages() {
    let index = DiscoveryIndex::new(vec![]);
    assert_eq!(index.page(&State::default()).pages, 1);
    let result = index.resolve("/projects/page/2/", None);
    assert_eq!(result.redirect.unwrap().location, "/");
    assert!(index.options.category.is_empty());
}

#[test]
fn landing_state_is_a_fixed_criterion_not_a_query_criterion() {
    let index = DiscoveryIndex::new((1..=65).map(|id| project(id, id, 0, "field")).collect());
    let state = read_state("/categories/education/page/2/", None);
    assert_eq!(state.page, 2);
    assert!(!state.has_criteria());
    assert_eq!(state.url(), "/categories/education/page/2/");
    let page = index.page(&state);
    assert_eq!((page.total, page.pages, page.indices.len()), (32, 2, 2));
    assert!(page.indices.iter().all(|&i| index.projects[i].id % 2 == 0));
    assert_eq!(index.count(Facet::Category, "education"), 32);
    assert_eq!(index.count(Facet::Category, "missing"), 0);
    let ids: Vec<_> = index
        .page(&read_state("/categories/education/", None))
        .indices
        .iter()
        .map(|&i| index.projects[i].latest_shared_at)
        .collect();
    assert!(ids.windows(2).all(|w| w[0] > w[1]), "newest first");
    assert!(parse_landing("/categories/a/b/").is_none());
    assert!(parse_landing("/categories/").is_none());
    assert!(parse_landing("/categories/a/page/").is_none());
    assert!(index_facet("/categories/").is_some());
}

#[test]
fn audience_landing_state_mirrors_category() {
    let index = DiscoveryIndex::new((1..=65).map(|id| project(id, id, 0, "field")).collect());
    let state = read_state("/audiences/researchers/page/2/", Some("audience=x&q=y"));
    assert_eq!(state.page, 2);
    assert!(!state.has_criteria());
    assert_eq!(state.url(), "/audiences/researchers/page/2/");
    assert_eq!(index.count(Facet::Audience, "researchers"), 65);
    assert_eq!(index.count(Facet::Audience, "missing"), 0);
    assert_eq!(index.page(&state).total, 65);
    assert!(parse_landing("/audiences/a/b/").is_none());
    assert!(parse_landing("/audiences/").is_none());
    assert!(parse_landing("/audiences/a/page/").is_none());
    assert_eq!(index_facet("/audiences/"), Some(Facet::Audience));
    assert!(wrkgn_web::discovery::is_discovery_path("/audiences/"));
    assert!(wrkgn_web::discovery::is_discovery_path(
        "/audiences/researchers/page/2/"
    ));
}

fn dated(id: i64, sources: &[&str], years: &[u16]) -> Discovery {
    Discovery {
        sources: sources.iter().map(|s| s.to_string()).collect(),
        shared_years: years.to_vec(),
        ..project(id, id, 0, "field")
    }
}

#[test]
fn date_range_matches_any_mention_year_and_source_is_any_of() {
    let index = DiscoveryIndex::new(vec![
        dated(1, &["monthly", "show-hn"], &[2019, 2024]),
        dated(2, &["show-hn"], &[2021]),
        dated(3, &["monthly"], &[2022]),
    ]);
    let ids = |state: State| -> Vec<i64> {
        let mut ids: Vec<_> = index
            .page(&state)
            .indices
            .iter()
            .map(|&i| index.projects[i].id)
            .collect();
        ids.sort();
        ids
    };
    let range = |from, to| State {
        from,
        to,
        ..State::default()
    };
    // Project 1 has mentions in 2019 and 2024 but none in between, yet matches
    // either end of the range.
    assert_eq!(ids(range(Some(2019), Some(2019))), [1]);
    assert_eq!(ids(range(Some(2024), None)), [1]);
    assert_eq!(ids(range(Some(2020), Some(2023))), [2, 3]);
    assert_eq!(ids(range(None, Some(2021))), [1, 2]);
    let source = |values: &[&str]| State {
        source: values.iter().map(|s| s.to_string()).collect(),
        ..State::default()
    };
    assert_eq!(ids(source(&["show-hn"])), [1, 2]);
    assert_eq!(ids(source(&["monthly"])), [1, 3]);
    assert_eq!(ids(source(&["monthly", "show-hn"])), [1, 2, 3]);
    assert_eq!(
        ids(State {
            source: vec!["show-hn".into()],
            from: Some(2020),
            ..State::default()
        }),
        [1, 2]
    );
    assert!(
        State {
            from: Some(2020),
            ..State::default()
        }
        .has_criteria()
    );
}

#[test]
fn date_and_source_urls_canonicalize() {
    let index = DiscoveryIndex::new(vec![
        dated(1, &["monthly", "show-hn"], &[2019, 2024]),
        dated(2, &["show-hn"], &[2021]),
    ]);
    let check = |input: &str| {
        let (path, query) = input.split_once('?').unwrap();
        index.resolve(path, Some(query)).redirect
    };
    let swapped = check("/?from=2024&to=2021").unwrap();
    assert_eq!(
        (swapped.status, swapped.location.as_str()),
        (301, "/?from=2021&to=2024")
    );
    let malformed = check("/?from=24&to=abc&source=show-hn").unwrap();
    assert_eq!(
        (malformed.status, malformed.location.as_str()),
        (301, "/?source=show-hn")
    );
    // Unknown source and years outside the published range are pruned.
    let unknown = check("/?source=other").unwrap();
    assert_eq!((unknown.status, unknown.location.as_str()), (302, "/"));
    let outside = check("/?from=2030").unwrap();
    assert_eq!((outside.status, outside.location.as_str()), (302, "/"));
    // Full bounds and all known sources are equivalent to no filter.
    let full = check("/?from=2019&to=2024&source=monthly&source=show-hn").unwrap();
    assert_eq!((full.status, full.location.as_str()), (302, "/"));
    assert!(check("/?from=2021&to=2021&source=show-hn").is_none());
    // Landing pages ignore the new parameters.
    let landing = index.resolve("/categories/education/", Some("from=2020&source=monthly"));
    assert_eq!(landing.redirect.unwrap().location, "/categories/education/");
}
