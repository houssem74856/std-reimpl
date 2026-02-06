use crate::{MyVec, my_iter::MyIter};

pub struct MyFilter<'a, T, P>
where
    P: FnMut(&T) -> bool,
{
    pub iter: MyIter<'a, T>,
    pub p: P,
}

impl<'a, T, P> MyFilter<'a, T, P>
where
    P: FnMut(&T) -> bool,
{
    pub fn collect(&mut self) -> MyVec<&'a T> {
        let mut result = MyVec::new();

        while let Some(item) = self.iter.next() {
            if (self.p)(item) {
                result.push(item);
            }
        }

        result
    }
}
