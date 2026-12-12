use crate::progamme::Programme;
use std::fs;
use std::io;

pub fn sauvegarder_generation(population: &[Programme], chemin: &str) -> io::Result<()> {
    let json = serde_json::to_string_pretty(population)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    fs::write(chemin, json)
}

pub fn charger_generation(chemin: &str) -> io::Result<Vec<Programme>> {
    let data = fs::read_to_string(chemin)?;
    serde_json::from_str(&data).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sauvegarde_et_chargement() {
        let chemin = "test_save_load_tmp.json";
        let pop_originale = vec![
            Programme {
                nom: "prog_001_050".to_string(),
                id: 1,
                last_gen: 0,
                prog64: 123456789,
                score: 420.5,
            },
            Programme {
                nom: "prog_002_050".to_string(),
                id: 2,
                last_gen: 0,
                prog64: 987654321,
                score: 500.0,
            },
        ];

        sauvegarder_generation(&pop_originale, chemin).unwrap();
        let pop_chargee = charger_generation(chemin).unwrap();
        let _ = fs::remove_file(chemin);

        assert_eq!(pop_originale.len(), pop_chargee.len());
        for (orig, loaded) in pop_originale.iter().zip(pop_chargee.iter()) {
            assert_eq!(orig.nom, loaded.nom);
            assert_eq!(orig.prog64, loaded.prog64);
            assert_eq!(orig.score, loaded.score);
        }
    }
}
