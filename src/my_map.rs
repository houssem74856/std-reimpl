use crate::{MyVec, my_iter::MyIter};

pub struct MyMap<'a, T, U, F>
where
    F: FnMut(&T) -> U,
{
    pub iter: &'a mut MyIter<'a, T>,
    pub f: F,
}

impl<'a, T, U, F> MyMap<'a, T, U, F>
where
    F: FnMut(&T) -> U,
{
    pub fn collect(&mut self) -> MyVec<U> {
        let mut results = MyVec::new();

        while let Some(item) = self.iter.next() {
            results.push((self.f)(&item));
        }

        results
    }
}
