use unidecode::unidecode;

pub fn normalize_name(name: &str) -> String {
    let mut normalized: String = name.trim().to_lowercase();
    
    // Articles à enlever
    let articles = [
        "the ", "a ", "an ",
        "le ", "la ", "les ", "l'",
        "el ", "los ", "las ",
        "der ", "die ", "das ",
        "il ", "lo ", "i ",
    ];
    
    for article in articles {
        if normalized.starts_with(article) {
            normalized = normalized.strip_prefix(article).unwrap().to_string();
            break;
        }
    }
    
    plain_letters(&normalized)
}

/// Lettres et chiffres seulement, en minuscules et sans accents, mots séparés d'une espace.
fn plain_letters(text: &str) -> String {
    unidecode(&text.to_lowercase())
        .chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn normalize_sort_name(name: &str) -> String {
    let name = name.trim();
    
    // Articles à déplacer à la fin (multilingues)
    let articles = [
        "The ", "the ",
        "A ", "a ",
        "An ", "an ",
        "Le ", "le ",
        "La ", "la ",
        "Les ", "les ",
        "L'", "l'",
        "El ", "el ",
        "Los ", "los ",
        "Las ", "las ",
        "Der ", "der ",
        "Die ", "die ",
        "Das ", "das ",
        "Il ", "il ",
        "Lo ", "lo ",
        "I ", "i ",
    ];
    
    for article in articles {
        if let Some(stripped) = name.strip_prefix(article) {
            let article_clean = article.trim();
            let article_capitalized = format!(
                "{}{}",
                article_clean.chars().next().unwrap().to_uppercase(),
                &article_clean[1..]
            );
            return format!("{}, {}", stripped, article_capitalized);
        }
    }
    
    // Pas d'article, retourne tel quel
    name.to_string()
}

/// Split un champ artiste brut en artistes individuels.
///
/// Gère les séparateurs courants dans les tags audio :
/// - `\0` (ID3v2.4 multi-value)
/// - `;`  (toujours safe)
/// - ` / ` (avec espaces — préserve "AC/DC")
/// - `feat.` / `ft.` / `featuring` (artiste principal + featured)
/// - ` vs. ` / ` vs `
/// - `,` seulement si pas de `&` dans le string (évite "Crosby, Stills & Nash")
///   et si chaque segment a 2+ mots (évite les faux positifs)
pub fn split_artists(raw: &str) -> Vec<String> {
    let raw = raw.trim();
    if raw.is_empty() {
        return vec![];
    }

    // 1. Null byte (ID3v2.4 multi-value standard)
    if raw.contains('\0') {
        return raw.split('\0')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
    }

    // 2. Point-virgule
    if raw.contains(';') {
        return raw.split(';')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
    }

    // 3. " / " avec espaces (pas AC/DC, pas Guns N'/Roses)
    if raw.contains(" / ") {
        return raw.split(" / ")
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
    }

    // 4. feat./ft./featuring → principal + featured
    // (?i) = case insensitive, \s+ = whitespace obligatoire autour
    let feat_patterns = [" feat. ", " feat ", " ft. ", " ft ", " featuring "];
    for pat in feat_patterns {
        if let Some(result) = split_once_ignore_case(raw, pat) { return result; }
    }

    // 5. " vs " / " vs. "
    let vs_patterns = [" vs. ", " vs "];
    for pat in vs_patterns {
        if let Some(result) = split_once_ignore_case(raw, pat) { return result; }
    }

    // 6. Virgule — prudent
    //    Ne PAS splitter si le string contient aussi '&' (pattern groupe : "Crosby, Stills & Nash")
    //    Ne splitter que si chaque segment a 2+ mots (évite faux positifs)
    if raw.contains(',') && !raw.contains('&') {
        let parts: Vec<String> = raw.split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if parts.len() >= 2 && parts.iter().all(|p| p.split_whitespace().count() >= 2) {
            return parts;
        }
    }

    // 7. Aucun split
    vec![raw.to_string()]
}

/// Ce qui précède et ce qui suit `pat` (en ASCII minuscule), les côtés vides retirés.
///
/// La casse est repliée en ASCII seulement : `to_lowercase` change la longueur de
/// certaines lettres (« İ »), et la position trouvée ne tomberait plus au même endroit.
fn split_once_ignore_case(raw: &str, pat: &str) -> Option<Vec<String>> {
    let pos = raw.to_ascii_lowercase().find(pat)?;
    let parts: Vec<String> = [&raw[..pos], &raw[pos + pat.len()..]]
        .into_iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    (!parts.is_empty()).then_some(parts)
}

/// Une liste en JSON, à lier en une seule valeur derrière `IN (SELECT value FROM json_each(?))` :
/// un « ? » par élément butait sur le nombre de variables qu'accepte SQLite.
pub fn json_list<S: serde::Serialize>(items: &[S]) -> String {
    serde_json::to_string(items).unwrap_or_else(|_| "[]".to_string())
}

/// Texte comparé par les recherches : minuscules, apostrophes courbes ramenées à « ' » (#95).
pub fn search_fold(text: &str) -> String {
    text.to_lowercase().replace(['’', '‘', 'ʼ', '`', '´'], "'")
}

/// Motif LIKE `%texte%` : l'apostrophe y devient `_` (un caractère), pour trouver « ' » comme « ’ ».
pub fn search_like(text: &str) -> String {
    format!("%{}%", search_fold(text.trim()).replace('\'', "_"))
}

/// Ce que cherche une requête. Le `LOWER` de SQLite ne connaît que l'ASCII : « édith » ne
/// trouvait pas « Édith Piaf », ni « кино » « Кино ». Les colonnes `*_normalized`, déjà
/// repliées par nous, comblent ce manque.
pub struct SearchPattern {
    /// `%texte%`, pour `LOWER(colonne)` et `library_tracks.title_normalized`.
    pub text: String,
    /// Le même sans accents, pour les noms passés par [`normalize_name`]. Sans aucune lettre
    /// (« !!! »), `-` : ces noms n'en contiennent jamais, rien n'est trouvé par ce biais.
    pub letters: String,
}

impl SearchPattern {
    pub fn new(query: &str) -> Self {
        let letters = plain_letters(query);
        Self {
            text: search_like(query),
            letters: if letters.is_empty() { "-".to_string() } else { format!("%{letters}%") },
        }
    }
}

/// Vrai si `name` contient `query`, sans tenir compte de la casse, des accents ni du type d'apostrophe.
pub fn search_matches(name: &str, query: &str) -> bool {
    let letters = plain_letters(query);
    search_fold(name).contains(&search_fold(query.trim())) || (!letters.is_empty() && plain_letters(name).contains(&letters))
}

#[cfg(test)]
mod tests;
