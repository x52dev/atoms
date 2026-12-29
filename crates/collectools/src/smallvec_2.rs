use std::alloc::Allocator;

use smallvec_2::SmallVec;

use super::{List, MutableList};

impl<T, const INLINE: usize, A: Allocator> List<T> for SmallVec<T, INLINE, A> {
    fn len(&self) -> usize {
        SmallVec::len(self)
    }

    fn get(&self, idx: usize) -> Option<&T> {
        <[_]>::get(self, idx)
    }
}

impl<T, const INLINE: usize, A: Allocator> MutableList<T> for SmallVec<T, INLINE, A> {
    fn append(&mut self, element: T) {
        self.push(element);
    }

    fn get_mut(&mut self, idx: usize) -> Option<&mut T> {
        <[_]>::get_mut(self, idx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn append_past_inline_capacity() {
        let mut values = SmallVec::<_, 1>::new();

        assert!(List::is_empty(&values));

        MutableList::append(&mut values, 1);
        MutableList::append(&mut values, 2);
        *MutableList::get_mut(&mut values, 0).unwrap() = 3;

        assert_eq!(List::len(&values), 2);
        assert_eq!(List::get(&values, 0), Some(&3));
        assert_eq!(List::get(&values, 1), Some(&2));
        assert_eq!(List::get(&values, 2), None);
        assert_eq!(MutableList::get_mut(&mut values, 2), None);
    }
}
