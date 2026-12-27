//! La file jouée sur l'appareil réseau : l'état seul, sans l'appareil. Tout ce qui décide du
//! morceau suivant est ici ; `network_output_service` exécute.

use std::path::PathBuf;

#[derive(Default)]
pub struct NetworkQueue {
    pub tracks: Vec<PathBuf>,
    pub index: usize,
    pub playing: bool,
    /// Chargement demandé à l'appareil, pas encore abouti : ce qu'il annonce d'ici là
    /// concerne le morceau d'avant.
    pub loading: bool,
    /// Jouée jusqu'au bout : un ajout reprend au premier morceau ajouté.
    finished: bool,
    /// Numéro du dernier chargement ; un arrêt ou un autre chargement périme les précédents.
    load: u64,
    /// Enchaînements faits par l'appareil et déjà suivis.
    advances: u64,
}

impl NetworkQueue {
    pub fn replace(&mut self, tracks: Vec<PathBuf>, start: usize) {
        self.index = start.min(tracks.len().saturating_sub(1));
        self.tracks = tracks;
        self.finished = false;
    }

    /// Ajoute en fin de file, ou juste après le morceau en cours (`next`) ; vrai s'il faut lancer
    /// la lecture.
    pub fn add(&mut self, tracks: &[PathBuf], next: bool) -> bool {
        let end = self.tracks.len();
        let at = if next && !self.finished { (self.index + 1).min(end) } else { end };
        self.tracks.splice(at..at, tracks.iter().cloned());
        if self.playing || self.loading || tracks.is_empty() {
            return false;
        }
        if self.finished {
            self.index = at;
            self.finished = false;
        }
        true
    }

    /// Se déplace de `step` morceaux ; hors de la file, rien ne change et rend faux.
    pub fn move_by(&mut self, step: isize) -> bool {
        match self.index.checked_add_signed(step).filter(|&index| index < self.tracks.len()) {
            Some(index) => {
                self.index = index;
                true
            }
            None => false,
        }
    }

    pub fn current(&self) -> Option<PathBuf> {
        self.tracks.get(self.index).cloned()
    }

    pub fn following(&self) -> Option<PathBuf> {
        self.tracks.get(self.index + 1).cloned()
    }

    /// Début d'un chargement ; son numéro est à rendre à [`loaded`](Self::loaded) ou [`failed`](Self::failed).
    pub fn begin_load(&mut self) -> u64 {
        self.load += 1;
        self.loading = true;
        self.load
    }

    pub fn is_current(&self, load: u64) -> bool {
        self.load == load
    }

    /// Le morceau joue ; `advances` : enchaînements comptés jusqu'ici. Faux si le chargement
    /// est périmé (arrêt ou autre morceau demandé entre-temps).
    pub fn loaded(&mut self, load: u64, advances: u64) -> bool {
        if !self.is_current(load) {
            return false;
        }
        self.loading = false;
        self.playing = true;
        self.finished = false;
        self.advances = advances;
        true
    }

    /// Le morceau n'a pas pu être chargé ; faux si le chargement est périmé.
    pub fn failed(&mut self, load: u64) -> bool {
        if !self.is_current(load) {
            return false;
        }
        self.loading = false;
        self.playing = false;
        true
    }

    /// L'appareil est passé seul au morceau suivant. Vrai si la file a bougé.
    pub fn follow(&mut self, advances: u64) -> bool {
        let steps = advances.saturating_sub(self.advances) as usize;
        self.advances = advances;
        self.index = (self.index + steps).min(self.tracks.len().saturating_sub(1));
        steps > 0
    }

    /// Plus rien à jouer.
    pub fn finish(&mut self) {
        self.playing = false;
        self.finished = true;
    }

    /// Arrêt demandé : un chargement en cours restera sans suite.
    pub fn stop(&mut self) {
        self.load += 1;
        self.loading = false;
        self.playing = false;
    }

    pub fn clear(&mut self) {
        self.tracks.clear();
        self.index = 0;
        self.finished = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(names: &[&str]) -> Vec<PathBuf> {
        names.iter().map(PathBuf::from).collect()
    }

    fn playing(names: &[&str], start: usize) -> NetworkQueue {
        let mut queue = NetworkQueue::default();
        queue.replace(paths(names), start);
        let load = queue.begin_load();
        assert!(queue.loaded(load, 0));
        queue
    }

    #[test]
    fn previous_on_the_first_track_and_next_on_the_last_keep_playing() {
        let mut queue = playing(&["a", "b"], 0);
        assert!(!queue.move_by(-1));
        assert!(queue.move_by(1));
        assert!(!queue.move_by(1));
        assert!(queue.playing && queue.index == 1);
    }

    #[test]
    fn a_track_added_after_the_end_plays_instead_of_the_last_one() {
        let mut queue = playing(&["a", "b"], 1);
        queue.finish();
        assert!(queue.add(&paths(&["c", "d"]), false));
        assert_eq!(queue.current(), Some(PathBuf::from("c")));
        // Arrêtée en chemin, la file reprend où elle en était
        let mut queue = playing(&["a", "b"], 0);
        queue.stop();
        assert!(queue.add(&paths(&["c"]), false));
        assert_eq!(queue.current(), Some(PathBuf::from("a")));
    }

    #[test]
    fn play_next_comes_right_after_the_current_track() {
        let mut queue = playing(&["a", "b"], 0);
        assert!(!queue.add(&paths(&["c", "d"]), true));
        assert_eq!(queue.tracks, paths(&["a", "c", "d", "b"]));
        let mut empty = NetworkQueue::default();
        assert!(empty.add(&paths(&["a"]), true));
        assert_eq!(empty.current(), Some(PathBuf::from("a")));
    }

    #[test]
    fn the_same_track_twice_in_a_row_is_played_twice_only() {
        let mut queue = playing(&["a", "a", "b"], 0);
        assert!(!queue.follow(0));
        assert!(queue.follow(1), "l'appareil a enchaîné sur la même piste");
        assert_eq!((queue.index, queue.following()), (1, Some(PathBuf::from("b"))));
    }

    #[test]
    fn a_stop_during_the_loading_wins() {
        let mut queue = NetworkQueue::default();
        queue.replace(paths(&["a"]), 0);
        let load = queue.begin_load();
        queue.stop();
        assert!(!queue.loaded(load, 0));
        assert!(!queue.playing && !queue.loading);
        // Un autre morceau demandé pendant le chargement : seul le dernier compte
        let (first, second) = (queue.begin_load(), queue.begin_load());
        assert!(!queue.failed(first) && queue.loading);
        assert!(queue.loaded(second, 3) && queue.playing);
        assert!(!queue.follow(3));
    }
}
