// Take a look at the license at the top of the repository in the LICENSE file.

use std::mem;

use glib::translate::*;

use crate::{AttrIterator, AttrList, Attribute, ffi};

impl AttrList {
    // rustdoc-stripper-ignore-next
    /// # Panics
    ///
    /// Panics if the start index of `attr` is greater than its end index.
    #[doc(alias = "pango_attr_list_change")]
    pub fn change(&mut self, attr: impl Into<Attribute>) {
        let attr = attr.into();
        // pango_attr_list_change() relies on this without checking it.
        assert!(
            attr.start_index() <= attr.end_index(),
            "start_index must not be greater than end_index"
        );
        unsafe {
            ffi::pango_attr_list_change(self.to_glib_none().0, attr.to_glib_none().0);
            mem::forget(attr); //As attr transferred fully
        }
    }

    #[cfg(feature = "v1_46")]
    #[cfg_attr(docsrs, doc(cfg(feature = "v1_46")))]
    #[doc(alias = "pango_attr_list_equal")]
    fn equal(&self, other_list: &AttrList) -> bool {
        unsafe {
            from_glib(ffi::pango_attr_list_equal(
                self.to_glib_none().0,
                other_list.to_glib_none().0,
            ))
        }
    }

    #[doc(alias = "pango_attr_list_filter")]
    #[must_use]
    pub fn filter<P: FnMut(&Attribute) -> bool>(&mut self, func: P) -> Option<AttrList> {
        // SAFETY: We have mutable access to the list.
        unsafe { self.filter_impl(func) }
    }

    // rustdoc-stripper-ignore-next
    /// # Safety
    ///
    /// Unless the caller has mutable access to the list, `func` must only
    /// inspect the attributes and always return `false`.
    unsafe fn filter_impl<P: FnMut(&Attribute) -> bool>(&self, func: P) -> Option<AttrList> {
        let mut func_data: P = func;
        unsafe extern "C" fn func_func<P: FnMut(&Attribute) -> bool>(
            attribute: *mut ffi::PangoAttribute,
            user_data: glib::ffi::gpointer,
        ) -> glib::ffi::gboolean {
            unsafe {
                let attribute = from_glib_borrow(attribute);
                let callback = user_data as *mut P;
                (*callback)(&attribute).into_glib()
            }
        }
        let func = Some(func_func::<P> as _);
        let super_callback0: &mut P = &mut func_data;
        unsafe {
            from_glib_full(ffi::pango_attr_list_filter(
                self.to_glib_none().0,
                func,
                super_callback0 as *mut _ as *mut _,
            ))
        }
    }

    #[doc(alias = "pango_attr_list_insert")]
    pub fn insert(&mut self, attr: impl Into<Attribute>) {
        unsafe {
            let attr = attr.into();
            ffi::pango_attr_list_insert(self.to_glib_none().0, attr.to_glib_none().0);
            mem::forget(attr); //As attr transferred fully
        }
    }

    #[doc(alias = "pango_attr_list_insert_before")]
    pub fn insert_before(&mut self, attr: impl Into<Attribute>) {
        unsafe {
            let attr = attr.into();
            ffi::pango_attr_list_insert_before(self.to_glib_none().0, attr.to_glib_none().0);
            mem::forget(attr); //As attr transferred fully
        }
    }

    #[doc(alias = "pango_attr_list_get_iterator")]
    #[doc(alias = "get_iterator")]
    pub fn iterator(&self) -> AttrIterator<'_> {
        unsafe { from_glib_full(ffi::pango_attr_list_get_iterator(self.to_glib_none().0)) }
    }

    // rustdoc-stripper-ignore-next
    /// # Panics
    ///
    /// Panics if `pos` or `len` is negative, or if the start index of an
    /// attribute in `other` is greater than its end index.
    #[doc(alias = "pango_attr_list_splice")]
    pub fn splice(&mut self, other: &AttrList, pos: i32, len: i32) {
        assert!(pos >= 0 && len >= 0, "pos and len must not be negative");
        // pango_attr_list_splice() passes each attribute of `other` to
        // pango_attr_list_change().
        let mut inverted = false;
        let check_range = |attr: &Attribute| {
            inverted |= attr.start_index() > attr.end_index();
            false
        };
        // SAFETY: check_range always returns false, so Pango removes no attributes.
        let _ = unsafe { other.filter_impl(check_range) };
        assert!(!inverted, "start_index must not be greater than end_index");
        unsafe {
            ffi::pango_attr_list_splice(self.to_glib_none().0, other.to_glib_none().0, pos, len);
        }
    }

    // rustdoc-stripper-ignore-next
    /// # Panics
    ///
    /// Panics if `pos`, `remove` or `add` is negative, or if `pos + remove` or
    /// `pos + add` does not fit in an `i32`.
    #[cfg(feature = "v1_44")]
    #[cfg_attr(docsrs, doc(cfg(feature = "v1_44")))]
    #[doc(alias = "pango_attr_list_update")]
    pub fn update(&mut self, pos: i32, remove: i32, add: i32) {
        assert!(
            pos >= 0 && remove >= 0 && add >= 0,
            "pos, remove and add must not be negative"
        );
        // pango_attr_list_update() computes `pos + remove` and `pos + add` as C ints.
        assert!(
            pos.checked_add(remove).is_some() && pos.checked_add(add).is_some(),
            "pos + remove and pos + add must fit in an i32"
        );
        unsafe {
            ffi::pango_attr_list_update(self.to_glib_none().0, pos, remove, add);
        }
    }
}

#[cfg(feature = "v1_46")]
#[cfg_attr(docsrs, doc(cfg(feature = "v1_46")))]
impl PartialEq for AttrList {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.equal(other)
    }
}

#[cfg(feature = "v1_46")]
#[cfg_attr(docsrs, doc(cfg(feature = "v1_46")))]
impl Eq for AttrList {}

#[cfg(feature = "v1_50")]
#[cfg_attr(docsrs, doc(cfg(feature = "v1_50")))]
impl std::str::FromStr for AttrList {
    type Err = glib::BoolError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_string(s)
    }
}
