use std::marker::PhantomData;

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
}
