use ouroboros::self_referencing;
use std::marker::PhantomPinned;
use std::ops::Range;
use std::pin::Pin;

struct SelfRefNoPin {
    data: String,
    slice: *const str,
}

impl SelfRefNoPin {
    fn new(data: String) -> Self {
        let mut this = Self {
            data,
            slice: "" as *const str,
        };

        let slice = this.data.as_str() as *const str;
        this.slice = slice;

        this
    }

    fn slice(&self) -> &str {
        // SAFETY: `slice` is initialized from `data` in `new`. This stays valid
        // while `data` is not mutated in a way that reallocates its buffer.
        unsafe { &*self.slice }
    }

    fn substring(&self, range: Range<usize>) -> Option<&str> {
        self.slice().get(range)
    }
}

struct SelfRefPinned {
    data: String,
    slice: *const str,
    _pin: PhantomPinned,
}

impl SelfRefPinned {
    fn new(data: String) -> Pin<Box<Self>> {
        let mut this = Box::pin(Self {
            data,
            slice: "" as *const str,
            _pin: PhantomPinned,
        });

        let slice = this.data.as_str() as *const str;

        // SAFETY: `this` is pinned before storing the raw pointer. We only update
        // the pointer field; we do not move `data` out of the pinned value.
        unsafe {
            Pin::as_mut(&mut this).get_unchecked_mut().slice = slice;
        }

        this
    }

    fn slice(self: Pin<&Self>) -> &str {
        // SAFETY: `slice` is initialized from `data` in `new`, and `data` stays
        // owned by this value for as long as `self` is alive.
        unsafe { &*self.get_ref().slice }
    }

    fn substring(self: Pin<&Self>, range: Range<usize>) -> Option<&str> {
        self.slice().get(range)
    }
}

struct IndexRef {
    data: String,
    slice_range: std::ops::Range<usize>,
}

impl IndexRef {
    fn new(data: String) -> Self {
        Self {
            data,
            slice_range: (0..1),
        }
    }

    fn substring(&self, range: Range<usize>) -> Option<&str> {
        self.data.get(range)
    }
}

#[self_referencing]
struct MacroRef {
    data: String,

    #[borrows(data)]
    slice: &'this str,
}

fn main() {
    let no_pin = SelfRefNoPin::new(String::from("new data test"));
    println!("no pin: {}", no_pin.slice());
    println!("no pin substring: {:?}", no_pin.substring(4..8));

    let pinned = SelfRefPinned::new(String::from("new data test"));
    println!("pinned: {}", pinned.as_ref().slice());
    println!("pinned substring: {:?}", pinned.as_ref().substring(4..8));

    let index_ref = IndexRef::new(String::from("new data test"));
    println!("index_ref substring: {:?}", index_ref.substring(0..4));

    let macro_ref = MacroRefBuilder {
        data: String::from("new data test"),
        slice_builder: |data| data,
    }
    .build();
    println!("macro_ref: {}", macro_ref.borrow_slice());
    println!(
        "macro_ref substring: {:?}",
        macro_ref.borrow_slice().get(4..8)
    );
}

#[cfg(test)]
mod tests {
    use super::{MacroRefBuilder, SelfRefNoPin, SelfRefPinned};

    #[test]
    fn no_pin_raw_slice_points_at_owned_data() {
        let self_ref = SelfRefNoPin::new(String::from("new data test"));

        assert_eq!(self_ref.slice(), "new data test");
    }

    #[test]
    fn pinned_raw_slice_points_at_owned_data() {
        let self_ref = SelfRefPinned::new(String::from("new data test"));

        assert_eq!(self_ref.as_ref().slice(), "new data test");
    }

    #[test]
    fn no_pin_returns_substring_from_raw_slice_pointer() {
        let self_ref = SelfRefNoPin::new(String::from("new data test"));

        assert_eq!(self_ref.substring(4..8), Some("data"));
    }

    #[test]
    fn pinned_returns_substring_from_raw_slice_pointer() {
        let self_ref = SelfRefPinned::new(String::from("new data test"));

        assert_eq!(self_ref.as_ref().substring(4..8), Some("data"));
    }

    #[test]
    fn no_pin_returns_none_for_invalid_utf8_boundary() {
        let self_ref = SelfRefNoPin::new(String::from("éclair"));

        assert_eq!(self_ref.substring(0..1), None);
    }

    #[test]
    fn pinned_returns_none_for_invalid_utf8_boundary() {
        let self_ref = SelfRefPinned::new(String::from("éclair"));

        assert_eq!(self_ref.as_ref().substring(0..1), None);
    }

    #[test]
    fn macro_ref_slice_borrows_owned_data() {
        let self_ref = MacroRefBuilder {
            data: String::from("new data test"),
            slice_builder: |data| data,
        }
        .build();

        assert_eq!(*self_ref.borrow_slice(), "new data test");
        assert_eq!(self_ref.borrow_slice().get(4..8), Some("data"));
    }
}
