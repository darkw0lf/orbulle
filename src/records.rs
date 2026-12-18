//! Tableau des meilleurs scores, enregistré dans ~/.local/share/orbulle/records.tsv.

use std::path::PathBuf;

pub const MAX_RECORDS: usize = 10;
pub const MAX_NAME: usize = 14;

#[derive(Clone)]
pub struct Record {
    pub score: u64,
    pub name: String,
    pub level: u32,
    pub date: String,
}

fn dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".local/share/orbulle")
}

pub fn load() -> Vec<Record> {
    let mut v: Vec<Record> = std::fs::read_to_string(dir().join("records.tsv"))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| {
            let mut f = l.split('\t');
            Some(Record {
                score: f.next()?.parse().ok()?,
                name: f.next()?.to_string(),
                level: f.next()?.parse().ok()?,
                date: f.next().unwrap_or("").to_string(),
            })
        })
        .collect();
    // Reprise de l'ancien fichier qui ne gardait que le meilleur score.
    if v.is_empty() {
        if let Some(best) = std::fs::read_to_string(dir().join("record")).ok().and_then(|s| s.trim().parse::<u64>().ok()) {
            if best > 0 {
                v.push(Record { score: best, name: "Ancien record".into(), level: 1, date: String::new() });
            }
        }
    }
    v.sort_by(|a, b| b.score.cmp(&a.score));
    v.truncate(MAX_RECORDS);
    v
}

fn save(v: &[Record]) {
    let _ = std::fs::create_dir_all(dir());
    let body: String = v.iter().map(|r| format!("{}\t{}\t{}\t{}\n", r.score, r.name, r.level, r.date)).collect();
    let _ = std::fs::write(dir().join("records.tsv"), body);
}

/// Le score entre-t-il dans le tableau ?
pub fn qualifies(v: &[Record], score: u64) -> bool {
    score > 0 && (v.len() < MAX_RECORDS || v.iter().any(|r| score > r.score))
}

/// Ajoute le record, enregistre, et renvoie sa position dans le tableau.
pub fn insert(v: &mut Vec<Record>, rec: Record) -> usize {
    let pos = v.iter().position(|r| rec.score > r.score).unwrap_or(v.len());
    v.insert(pos, rec);
    v.truncate(MAX_RECORDS);
    save(v);
    pos
}

pub fn last_name() -> String {
    std::fs::read_to_string(dir().join("name")).map(|s| s.trim().to_string()).unwrap_or_default()
}

pub fn save_name(name: &str) {
    let _ = std::fs::create_dir_all(dir());
    let _ = std::fs::write(dir().join("name"), name);
}

/// Date du jour au format JJ/MM/AAAA (heure UTC), sans dépendance externe.
pub fn today() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let days = (secs / 86_400) as i64;
    // Algorithme « civil_from_days » de Howard Hinnant.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{d:02}/{m:02}/{y}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(score: u64) -> Record {
        Record { score, name: "x".into(), level: 1, date: String::new() }
    }

    #[test]
    fn qualifie_seulement_si_assez_haut() {
        let full: Vec<Record> = (1..=10).rev().map(|s| rec(s * 100)).collect();
        assert!(!qualifies(&full, 50));
        assert!(!qualifies(&full, 100));
        assert!(qualifies(&full, 101));
        assert!(qualifies(&[], 1));
        assert!(!qualifies(&[], 0));
    }

    #[test]
    fn date_au_format_francais() {
        let d = today();
        assert_eq!(d.len(), 10);
        assert_eq!(&d[2..3], "/");
        assert_eq!(&d[5..6], "/");
        assert!(d.ends_with("2026") || d[6..].parse::<u32>().unwrap() > 2025);
    }
}
