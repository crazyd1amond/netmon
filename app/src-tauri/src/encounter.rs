use crate::db::Species;
use rand::{Rng, thread_rng};
use std::time::{SystemTime, UNIX_EPOCH};

/// Cool-down period in seconds (10 minutes)
pub const COOLDOWN_SECONDS: i64 = 10 * 60;

/// Check if a spawn should happen based on cooldown
pub fn should_spawn(host: &str, last_ts: Option<i64>, now: i64) -> bool {
    match last_ts {
        Some(last) => {
            let elapsed = now - last;
            elapsed >= COOLDOWN_SECONDS
        }
        None => true, // Never spawned before
    }
}

/// Rarity weights for encounter rolls
#[derive(Debug, Clone, Copy)]
struct RarityWeight {
    rarity: &'static str,
    weight: i32,
}

const RARITY_WEIGHTS: &[RarityWeight] = &[
    RarityWeight { rarity: "common", weight: 70 },
    RarityWeight { rarity: "rare", weight: 20 },
    RarityWeight { rarity: "epic", weight: 8 },
    RarityWeight { rarity: "legendary", weight: 2 },
];

/// Roll a random species from a pool, weighted by rarity
pub fn roll_encounter(pool: &[Species]) -> Option<Species> {
    if pool.is_empty() {
        return None;
    }

    // Calculate total weight
    let total_weight: i32 = pool.iter()
        .map(|species| {
            RARITY_WEIGHTS.iter()
                .find(|&rw| rw.rarity == species.rarity.to_lowercase())
                .map(|rw| rw.weight)
                .unwrap_or(10) // Default weight if rarity not found
        })
        .sum();

    if total_weight <= 0 {
        return None;
    }

    // Generate random number
    let mut rng = thread_rng();
    let mut roll = rng.gen_range(0..total_weight);

    // Find the species corresponding to the roll
    for species in pool {
        let weight = RARITY_WEIGHTS.iter()
            .find(|&rw| rw.rarity == species.rarity.to_lowercase())
            .map(|rw| rw.weight)
            .unwrap_or(10);

        if roll < weight {
            return Some(species.clone());
        }
        roll -= weight;
    }

    // Fallback: return first species
    Some(pool[0].clone())
}

/// Catch success rates by rarity
fn catch_rate(rarity: &str) -> f64 {
    match rarity.to_lowercase().as_str() {
        "common" => 0.7,   // 70%
        "rare" => 0.5,     // 50%
        "epic" => 0.3,     // 30%
        "legendary" => 0.1, // 10%
        _ => 0.5,          // Default 50%
    }
}

/// Roll for catch success based on rarity
pub fn roll_catch(rarity: &str) -> bool {
    let rate = catch_rate(rarity);
    let mut rng = thread_rng();
    rng.gen_bool(rate)
}

/// Get current timestamp in seconds
pub fn current_timestamp() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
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
        ]
    }

    #[test]
    fn test_should_spawn() {
        let now = current_timestamp();

        // Never spawned before -> should spawn
        assert!(should_spawn("example.com", None, now));

        // Spawned recently (5 minutes ago) -> should not spawn
        let five_minutes_ago = now - 5 * 60;
        assert!(!should_spawn("example.com", Some(five_minutes_ago), now));

        // Spawned long ago (15 minutes ago) -> should spawn
        let fifteen_minutes_ago = now - 15 * 60;
        assert!(should_spawn("example.com", Some(fifteen_minutes_ago), now));

        // Exactly at cooldown boundary -> should spawn
        let exactly_cooldown_ago = now - COOLDOWN_SECONDS;
        assert!(should_spawn("example.com", Some(exactly_cooldown_ago), now));
    }

    #[test]
    fn test_roll_encounter() {
        let species = create_test_species();

        // Should return some species from the pool
        let result = roll_encounter(&species);
        assert!(result.is_some());
        let result_species = result.unwrap();
        assert!(species.iter().any(|s| s.id == result_species.id));

        // Empty pool should return None
        let empty: Vec<Species> = Vec::new();
        assert!(roll_encounter(&empty).is_none());

        // Test with single species
        let single = vec![species[0].clone()];
        let result = roll_encounter(&single);
        assert_eq!(result.unwrap().id, "bitling");
    }

    #[test]
    fn test_roll_encounter_weight_distribution() {
        // Create species with different rarities
        let species = vec![
            Species {
                id: "common1".to_string(),
                name: "".to_string(),
                element: "".to_string(),
                rarity: "common".to_string(),
                asset_dir: "".to_string(),
                description: "".to_string(),
            },
            Species {
                id: "rare1".to_string(),
                name: "".to_string(),
                element: "".to_string(),
                rarity: "rare".to_string(),
                asset_dir: "".to_string(),
                description: "".to_string(),
            },
        ];

        // Run many iterations to check distribution (roughly)
        let mut common_count = 0;
        let mut rare_count = 0;
        let iterations = 10000;

        for _ in 0..iterations {
            let result = roll_encounter(&species).unwrap();
            if result.id == "common1" {
                common_count += 1;
            } else if result.id == "rare1" {
                rare_count += 1;
            }
        }

        // Common should be more frequent than rare
        assert!(common_count > rare_count);

        // Rough distribution check (allowing some randomness)
        let common_ratio = common_count as f64 / iterations as f64;
        assert!(common_ratio > 0.6 && common_ratio < 0.8); // Should be around 70%
    }

    #[test]
    fn test_roll_catch() {
        // Test multiple rarities
        let rarities = ["common", "rare", "epic", "legendary"];

        for rarity in rarities {
            let mut successes = 0;
            let iterations = 1000;

            for _ in 0..iterations {
                if roll_catch(rarity) {
                    successes += 1;
                }
            }

            // Success rate should be roughly correct
            let success_rate = successes as f64 / iterations as f64;
            let expected_rate = catch_rate(rarity);

            // Allow ±10% margin for randomness
            assert!(
                success_rate >= expected_rate - 0.1 && success_rate <= expected_rate + 0.1,
                "Rarity {}: expected rate {}, got {}",
                rarity,
                expected_rate,
                success_rate
            );
        }
    }

    #[test]
    fn test_catch_rate() {
        assert_eq!(catch_rate("common"), 0.7);
        assert_eq!(catch_rate("rare"), 0.5);
        assert_eq!(catch_rate("epic"), 0.3);
        assert_eq!(catch_rate("legendary"), 0.1);
        assert_eq!(catch_rate("unknown"), 0.5); // Default
    }

    #[test]
    fn test_current_timestamp() {
        let ts1 = current_timestamp();
        let ts2 = current_timestamp();

        // Timestamps should be close (within a few seconds)
        assert!(ts2 >= ts1);
        assert!(ts2 - ts1 <= 5); // Allow up to 5 seconds difference
    }
}