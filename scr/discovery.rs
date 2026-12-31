use std::env;

#[derive(Debug, Clone)]
pub struct LaunchCandidate {
    pub program: String,
    pub prefix_args: Vec<String>,
    pub score: i32,
}

pub struct DiscoveryEngine;

impl DiscoveryEngine {
    pub fn select_best_candidate() -> LaunchCandidate {
        let os = env::consts::OS;
        let mut candidates = Vec::new();

        match os {
            "macos" => candidates.push(LaunchCandidate {
                program: "open".into(),
                prefix_args: vec![],
                score: 100,
            }),
            "windows" => candidates.push(LaunchCandidate {
                program: "cmd".into(),
                prefix_args: vec!["/C".into(), "start".into(), "".into()],
                score: 100,
            }),
            _ => {
                candidates.push(LaunchCandidate {
                    program: "xdg-open".into(),
                    prefix_args: vec![],
                    score: 90,
                });
                candidates.push(LaunchCandidate {
                    program: "gio".into(),
                    prefix_args: vec!["open".into()],
                    score: 80,
                });
            }
        }

        if env::var_os("BROWSER").is_some() {
            for c in &mut candidates {
                c.score += 5;
            }
        }

        candidates.sort_by(|a, b| b.score.cmp(&a.score));
        candidates
            .into_iter()
            .next()
            .expect("At least one candidate must exist")
    }
}