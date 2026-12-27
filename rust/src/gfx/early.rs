//! O que leva mais do que um quadro para pintar e se sabe antes que vai ser preciso: pinta-se em outra linha de
//! execução. Quem precisar antes da hora espera só o que falta, e o resultado é o mesmo.

use super::pen::Letters;
use std::cell::OnceCell;
use std::sync::{Arc, OnceLock, Weak};

struct Work<T> {
    made: OnceLock<T>,
    make: Box<dyn Fn() -> T + Send + Sync>,
}

pub struct Early<T>(Arc<Work<T>>);

impl<T> Clone for Early<T> {
    fn clone(&self) -> Early<T> {
        Early(self.0.clone())
    }
}

impl<T> Early<T> {
    pub fn new(make: impl Fn() -> T + Send + Sync + 'static) -> Early<T> {
        Early(Arc::new(Work { made: OnceLock::new(), make: Box::new(make) }))
    }

    /// Pronto na hora ou, se ainda não está, assim que ficar.
    pub fn get(&self) -> &T {
        self.0.made.get_or_init(&self.0.make)
    }

    pub fn is_ready(&self) -> bool {
        self.0.made.get().is_some()
    }
}

/// Faz estes por trás, um de cada vez e nesta ordem. O que ninguém mais guarda não se faz.
pub fn make_behind<T: Send + Sync + 'static>(all: impl IntoIterator<Item = Early<T>>) {
    let all: Vec<Weak<Work<T>>> = all.into_iter().map(|early| Arc::downgrade(&early.0)).collect();
    if all.is_empty() {
        return;
    }
    let work = move || {
        for one in all {
            if let Some(work) = one.upgrade() {
                Early(work).get();
            }
        }
    };
    // Sem outra linha de execução, cada um se faz quando for preciso.
    let _ = std::thread::Builder::new().name("pintura".to_string()).spawn(work);
}

thread_local! {
    static LETTERS: OnceCell<Option<Letters>> = const { OnceCell::new() };
}

/// As letras de papel, lidas uma vez em cada linha de execução que pinta. `None` se não puderem ser lidas.
pub fn with_letters<T>(paint: impl FnOnce(&Letters) -> T) -> Option<T> {
    LETTERS.with(|letters| letters.get_or_init(Letters::read).as_ref().map(paint))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn early_what_is_made_behind_is_made_once_and_what_nobody_keeps_is_not_made() {
        static MADE: AtomicUsize = AtomicUsize::new(0);
        let count = || MADE.fetch_add(1, Ordering::Relaxed);
        let (kept, dropped) = (Early::new(count), Early::new(count));
        let last = Early::new(|| 7);
        make_behind([dropped]);
        make_behind([kept.clone()]);
        assert_eq!(kept.get(), kept.get());
        assert!(kept.is_ready() && !last.is_ready());
        assert_eq!(*last.get(), 7);
        assert_eq!(MADE.load(Ordering::Relaxed), 1)
    }
}
