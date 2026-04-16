use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use crate::db::Species;

/// Category for hostname classification
#[derive(Debug, Clone, PartialEq)]
pub enum Category {
    Social,
    Shopping,
    Tech,
    News,
    Education,
    Entertainment,
    Other,
}

/// Classify a hostname into a category based on TLD and keywords
pub fn hostname_category(host: &str) -> Category {
    let host_lower = host.to_lowercase();

    // Extract domain parts
    let parts: Vec<&str> = host_lower.split('.').collect();

    // Check for keywords in domain name
    if host_lower.contains("twitter") || host_lower.contains("facebook") ||
       host_lower.contains("instagram") || host_lower.contains("tiktok") {
        return Category::Social;
    }

    if host_lower.contains("amazon") || host_lower.contains("ebay") ||
       host_lower.contains("shop") || host_lower.contains("store") {
        return Category::Shopping;
    }

    if host_lower.contains("github") || host_lower.contains("stackoverflow") ||
       host_lower.contains("gitlab") || host_lower.contains("tech") {
        return Category::Tech;
    }

    if host_lower.contains("news") || host_lower.contains("bbc") ||
       host_lower.contains("cnn") || host_lower.contains("reuters") {
        return Category::News;
    }

    if host_lower.contains("edu") || host_lower.contains("academy") ||
       host_lower.contains("course") || host_lower.contains("learn") {
        return Category::Education;
    }

    if host_lower.contains("youtube") || host_lower.contains("netflix") ||
       host_lower.contains("twitch") || host_lower.contains("game") {
        return Category::Entertainment;
    }

    // Check TLD
    if let Some(last_part) = parts.last() {
        match *last_part {
            "com" => Category::Shopping, // Default for .com
            "org" => Category::Education,
            "edu" => Category::Education,
            "gov" => Category::News,
            "net" => Category::Tech,
            "io" => Category::Tech,
            "dev" => Category::Tech,
            _ => Category::Other,
        }
    } else {
        Category::Other
    }
}

/// Deterministic hash to select up to 3 species for a hostname.
/// Each species gets a hash-derived rank based on (hostname, species id);
/// the 3 lowest-ranked species are picked. This is stable per host yet
/// varies meaningfully across hosts.
pub fn hostname_to_pool(host: &str, all_species: &[Species]) -> Vec<String> {
    if all_species.is_empty() {
        return Vec::new();
    }

    let mut ranked: Vec<(u64, &str)> = all_species
        .iter()
        .map(|s| {
            let mut hasher = DefaultHasher::new();
            host.hash(&mut hasher);
            s.id.hash(&mut hasher);
            (hasher.finish(), s.id.as_str())
        })
        .collect();

    ranked.sort_by_key(|(rank, _)| *rank);
    ranked
        .into_iter()
        .take(3)
        .map(|(_, id)| id.to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_species() -> Vec<Species> {
        vec![
            Species {
                id: "bitling".to_string(),
                name: "比特灵".to_string(),
                element: "ghost".to_string(),
                rarity: "common".to_string(),
                asset_dir: "assets/sprites/bitling".to_string(),
                description: "基础网络幽灵".to_string(),
            },
            Species {
                id: "cachix".to_string(),
                name: "缓存兽".to_string(),
                element: "gold".to_string(),
                rarity: "common".to_string(),
                asset_dir: "assets/sprites/cachix".to_string(),
                description: "贪婪小兽".to_string(),
            },
            Species {
                id: "sparky".to_string(),
                name: "电火花".to_string(),
                element: "electric".to_string(),
                rarity: "rare".to_string(),
                asset_dir: "assets/sprites/sparky".to_string(),
                description: "测试稀有精灵".to_string(),
            },
            Species {
                id: "glitch".to_string(),
                name: "故障兽".to_string(),
                element: "glitch".to_string(),
                rarity: "epic".to_string(),
                asset_dir: "assets/sprites/glitch".to_string(),
                description: "测试史诗精灵".to_string(),
            },
        ]
    }

    #[test]
    fn test_hostname_category() {
        // Social
        assert_eq!(hostname_category("twitter.com"), Category::Social);
        assert_eq!(hostname_category("facebook.com"), Category::Social);

        // Shopping
        assert_eq!(hostname_category("amazon.com"), Category::Shopping);
        assert_eq!(hostname_category("ebay.com"), Category::Shopping);

        // Tech
        assert_eq!(hostname_category("github.com"), Category::Tech);
        assert_eq!(hostname_category("stackoverflow.com"), Category::Tech);

        // News
        assert_eq!(hostname_category("news.bbc.co.uk"), Category::News);
        assert_eq!(hostname_category("cnn.com"), Category::News);

        // Education
        assert_eq!(hostname_category("harvard.edu"), Category::Education);
        assert_eq!(hostname_category("coursera.org"), Category::Education);

        // Entertainment
        assert_eq!(hostname_category("youtube.com"), Category::Entertainment);
        assert_eq!(hostname_category("netflix.com"), Category::Entertainment);

        // TLD-based
        assert_eq!(hostname_category("example.com"), Category::Shopping); // .com default
        assert_eq!(hostname_category("example.org"), Category::Education);
        assert_eq!(hostname_category("example.gov"), Category::News);
        assert_eq!(hostname_category("example.net"), Category::Tech);
        assert_eq!(hostname_category("example.io"), Category::Tech);
        assert_eq!(hostname_category("example.dev"), Category::Tech);

        // Unknown
        assert_eq!(hostname_category("example.xyz"), Category::Other);
    }

    #[test]
    fn test_hostname_to_pool_deterministic() {
        let species = create_test_species();

        // Same hostname should produce same pool
        let pool1 = hostname_to_pool("example.com", &species);
        let pool2 = hostname_to_pool("example.com", &species);
        assert_eq!(pool1, pool2);

        // Different hostnames should (usually) produce different pools
        let pool3 = hostname_to_pool("example.org", &species);
        assert_ne!(pool1, pool3);

        // Pool should have up to 3 species
        assert!(pool1.len() <= 3);
        assert!(!pool1.is_empty());

        // All selected species should exist in the input
        for species_id in &pool1 {
            assert!(species.iter().any(|s| &s.id == species_id));
        }
    }

    #[test]
    fn test_hostname_to_pool_with_few_species() {
        let single_species = vec![Species {
            id: "bitling".to_string(),
            name: "比特灵".to_string(),
            element: "ghost".to_string(),
            rarity: "common".to_string(),
            asset_dir: "assets/sprites/bitling".to_string(),
            description: "基础网络幽灵".to_string(),
        }];

        let pool = hostname_to_pool("example.com", &single_species);
        assert_eq!(pool.len(), 1);
        assert_eq!(pool[0], "bitling");

        // Empty species list
        let empty: Vec<Species> = Vec::new();
        let empty_pool = hostname_to_pool("example.com", &empty);
        assert!(empty_pool.is_empty());
    }
}