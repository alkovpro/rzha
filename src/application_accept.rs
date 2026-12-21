#[cfg(app_accept)]
mod accept {
    use super::{MediaType, Value};
    use std::cmp::Ordering;
    use std::collections::BTreeMap;

    struct Range {
        main: String,
        sub: String,
        params: BTreeMap<String, String>,
        quality: f64,
        specificity: u8,
    }
    impl Range {
        fn parse(raw: &str) -> Self {
            let media = MediaType::parse(raw);
            let (main, sub) = media.name.split_once('/').unwrap_or((&media.name, ""));
            let mut params = media.params;
            let quality = params
                .remove("q")
                .and_then(|q| super::super::super::to_python_float(Value::text(q)).ok()?.as_float().ok())
                .unwrap_or(1.);
            let quality = if quality < 0. || quality > 1. {
                1.
            } else {
                format!("{quality:.3}").parse().unwrap_or(1.)
            };
            let specificity = if main == "*" {
                0
            } else if sub == "*" {
                1
            } else if params.is_empty() {
                2
            } else {
                3
            };
            Self {
                main: main.into(),
                sub: sub.into(),
                params,
                quality,
                specificity,
            }
        }
        fn matches(&self, accepted: &Self) -> bool {
            fn matches_type(a: &str, b: &str) -> bool {
                !a.is_empty() && !b.is_empty() && (a == b || a == "*" || b == "*")
            }
            matches_type(&self.main, &accepted.main)
                && matches_type(&self.sub, &accepted.sub)
                && (accepted.params.is_empty() || self.params == accepted.params)
        }
    }
    fn quality(a: &Range, b: &Range) -> Ordering {
        b.quality.partial_cmp(&a.quality).unwrap_or(Ordering::Equal)
    }
    pub(in super::super) fn choices(header: Option<&str>) -> Value {
        let mut accepted: Vec<_> = header
            .unwrap_or("*/*")
            .split(',')
            .filter(|s| !s.trim().is_empty())
            .map(Range::parse)
            .filter(|r| r.quality != 0.)
            .collect();
        accepted.sort_by(|a, b| quality(a, b).then_with(|| b.specificity.cmp(&a.specificity)));
        let mut precedence: Vec<_> = (0..accepted.len()).collect();
        precedence.sort_by(|&a, &b| {
            accepted[b]
                .specificity
                .cmp(&accepted[a].specificity)
                .then_with(|| quality(&accepted[a], &accepted[b]))
        });
        static OFFERS: &[&[&str]] = include!(env!("DJANGO_APP_ACCEPT_OFFERS"));
        Value::list(
            OFFERS
                .iter()
                .map(|options| {
                    options
                        .iter()
                        .filter_map(|s| {
                            let offered = Range::parse(s);
                            precedence
                                .iter()
                                .find(|&&i| offered.matches(&accepted[i]))
                                .map(|&rank| (rank, *s))
                        })
                        .min_by_key(|(rank, _)| *rank)
                        .map_or(Value::None, |(_, s)| Value::text(s.into()))
                })
                .collect(),
        )
    }
}

#[cfg(app_accept)]
pub(super) use self::accept::choices;
