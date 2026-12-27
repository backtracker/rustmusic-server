use super::{search_fold, search_like};

#[test]
fn searches_ignore_the_kind_of_apostrophe() {
    assert_eq!(search_fold("D’Angelo"), search_fold("d'angelo"));
    assert_eq!(search_like(" D'Angelo "), "%d_angelo%");
    assert_eq!(search_like("Nirvana"), "%nirvana%");
}

#[test]
fn searches_ignore_accents_in_every_alphabet() {
    use super::{SearchPattern, normalize_name, search_matches};
    let pattern = SearchPattern::new("Édith");
    assert_eq!((pattern.text.as_str(), pattern.letters.as_str()), ("%édith%", "%edith%"));
    assert!(normalize_name("КИНО").contains(SearchPattern::new("кино").letters.trim_matches('%')));
    assert_eq!(SearchPattern::new("!!!").letters, "-", "aucune lettre : rien par ce biais");
    assert!(search_matches("Édith Piaf", "édith") && search_matches("Antonín Dvořák", "dvorak"));
    assert!(!search_matches("Édith Piaf", "!!!"));
}

/// « İ » s'allonge en passant en minuscules : la coupure tombait au milieu d'une lettre et
/// faisait échouer le scan du fichier.
#[test]
fn featured_artists_split_whatever_the_alphabet() {
    use super::split_artists;
    assert_eq!(split_artists("İbrahim Tatlıses Feat. Şivan"), ["İbrahim Tatlıses", "Şivan"]);
    assert_eq!(split_artists("İİ vs Şivan"), ["İİ", "Şivan"]);
}
