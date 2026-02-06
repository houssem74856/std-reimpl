use std::marker::PhantomData;

use crate::my_filter::MyFilter;
use crate::my_map::MyMap;

pub struct MyIter<'a, T> {
    pub ptr: *const T,
    pub end: *const T,
    pub _marker: PhantomData<&'a T>,
}

impl<'a, T> MyIter<'a, T> {
    pub fn next(&mut self) -> Option<&'a T> {
        if self.ptr == self.end {
            return None;
        } else {
            unsafe {
                let item = &*self.ptr;
                self.ptr = self.ptr.add(1);
                Some(item)
            }
        }
    }

    pub fn map<U, F>(self, f: F) -> MyMap<'a, T, U, F>
    where
        F: FnMut(&T) -> U,
    {
        MyMap { iter: self, f }
    }

    pub fn filter<P>(self, p: P) -> MyFilter<'a, T, P>
    where
        P: FnMut(&T) -> bool,
    {
        MyFilter { iter: self, p }
    }
}
