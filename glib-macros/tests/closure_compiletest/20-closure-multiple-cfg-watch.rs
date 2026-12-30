use glib::closure;

fn main() {
    closure!(
        #[cfg(all())]
        #[watch] first,
        #[cfg(any())]
        #[watch] second,
        move || {},
    );
}
