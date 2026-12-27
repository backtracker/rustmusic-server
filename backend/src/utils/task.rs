//! Tâche de fond exclusive et annulable : une seule passe à la fois.

use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};

pub struct Task {
    running: AtomicBool,
    cancel_requested: AtomicBool,
    /// Bibliothèque concernée par la passe en cours ; 0 : aucune en particulier.
    library: AtomicI64,
}

impl Task {
    pub const fn new() -> Self {
        Self { running: AtomicBool::new(false), cancel_requested: AtomicBool::new(false), library: AtomicI64::new(0) }
    }

    /// Réserve la tâche ; `None` si elle tourne déjà (deux passes se marchaient dessus).
    pub fn start(&'static self) -> Option<TaskToken> {
        if self.running.swap(true, Ordering::SeqCst) {
            return None;
        }
        self.cancel_requested.store(false, Ordering::SeqCst);
        Some(TaskToken(self))
    }

    /// Comme [`Task::start`], pour une passe qui ne concerne qu'une bibliothèque.
    pub fn start_for(&'static self, library_id: i64) -> Option<TaskToken> {
        let token = self.start()?;
        self.library.store(library_id, Ordering::SeqCst);
        Some(token)
    }

    /// La bibliothèque de la passe en cours, si elle n'en concerne qu'une.
    pub fn library(&self) -> Option<i64> {
        Some(self.library.load(Ordering::SeqCst)).filter(|id| *id != 0)
    }

    /// Une passe est-elle en cours ? (le serveur refuse d'en lancer une seconde)
    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    /// Lisible sans le jeton, depuis un thread bloquant.
    pub fn is_cancel_requested(&self) -> bool {
        self.cancel_requested.load(Ordering::SeqCst)
    }

    /// Demande l'arrêt ; vrai si une passe était en cours.
    pub fn cancel(&self) -> bool {
        let was_running = self.running.load(Ordering::SeqCst);
        if was_running {
            self.cancel_requested.store(true, Ordering::SeqCst);
        }
        was_running
    }
}

/// Tant qu'il vit, la tâche est occupée.
pub struct TaskToken(&'static Task);

impl TaskToken {
    pub fn is_cancelled(&self) -> bool {
        self.0.cancel_requested.load(Ordering::SeqCst)
    }

    /// Pause entre deux requêtes, interrompue par une annulation.
    pub async fn sleep(&self, ms: u64) {
        let mut remaining = ms;
        while remaining > 0 && !self.is_cancelled() {
            let step = remaining.min(100);
            tokio::time::sleep(std::time::Duration::from_millis(step)).await;
            remaining -= step;
        }
    }
}

impl Drop for TaskToken {
    fn drop(&mut self) {
        self.0.library.store(0, Ordering::SeqCst);
        self.0.running.store(false, Ordering::SeqCst);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_library_of_a_pass_is_forgotten_when_it_ends() {
        static TASK: Task = Task::new();

        let token = TASK.start_for(7).unwrap();
        assert_eq!(TASK.library(), Some(7));
        assert!(TASK.start_for(8).is_none(), "une seule passe à la fois");
        assert_eq!(TASK.library(), Some(7));

        drop(token);
        assert_eq!(TASK.library(), None);
        let _token = TASK.start().unwrap();
        assert_eq!(TASK.library(), None);
    }
}
