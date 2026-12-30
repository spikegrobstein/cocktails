//! US retailer search destinations; constructing links never contacts a store.

/// One supported store and its public ingredient-search endpoint.
#[derive(Debug, Clone, Copy)]
pub struct Retailer {
    /// Human-readable store name.
    pub name: &'static str,

    /// Fixed HTTP(S) search endpoint, independent of user input.
    endpoint: &'static str,

    /// Site-specific query parameter containing the ingredient display name.
    parameter: &'static str,
}

impl Retailer {
    /// US store searches in deterministic menu order.
    ///
    /// Shipping, prices, and stock depend on the retailer and user's location.
    pub fn all() -> &'static [Self] {
        &[
            Self {
                name: "BevMo",
                endpoint: "https://bevmo.com/search",
                parameter: "q",
            },
            Self {
                name: "Curiada",
                endpoint: "https://curiada.com/search",
                parameter: "q",
            },
            Self {
                name: "Total Wine",
                endpoint: "https://www.totalwine.com/search/all",
                parameter: "text",
            },
            Self {
                name: "ReserveBar",
                endpoint: "https://reservebar.com/search",
                parameter: "q",
            },
            Self {
                name: "The Liquor Barn",
                endpoint: "https://theliquorbarn.com/search",
                parameter: "q",
            },
        ]
    }

    /// Encode the exact ingredient name as a single query value.
    ///
    /// Spaces, accents, punctuation, and URL syntax remain query data, never a
    /// host/path/fragment override. This function performs no network requests.
    pub fn search_url(&self, ingredient_name: &str) -> String {
        let mut url = url::Url::parse(self.endpoint).expect("validated fixed retailer endpoint");
        url.query_pairs_mut()
            .append_pair(self.parameter, ingredient_name);
        url.into()
    }
}
