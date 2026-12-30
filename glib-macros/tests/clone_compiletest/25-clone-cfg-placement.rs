use glib::clone;

fn main() {
    clone!(#[strong] #[cfg(all())] value, move || {});
    clone!(#[cfg(all())] #[upgrade_or_default] move || {});
    clone!(#[cfg(all())] move || {});
    clone!(#[cfg(all())]);
    clone!(#[cfg_attr(all(), cfg(any()))] #[strong] value, move || {});
}
