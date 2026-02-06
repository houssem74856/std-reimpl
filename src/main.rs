use std::alloc::{Layout, alloc, dealloc, realloc};
use std::fmt::{Debug, Formatter, Result as FmtResult};
use std::marker::PhantomData;
use std::ops::{Index, IndexMut};
use std::ptr;
use std::ptr::NonNull;

use crate::my_iter::MyIter;

mod my_filter;
mod my_iter;
mod my_map;

struct MyVec<T> {
    ptr: NonNull<T>,
    len: usize,
    capacity: usize,
}

impl<T> MyVec<T> {
    fn new() -> Self {
        MyVec {
            ptr: NonNull::dangling(),
            len: 0,
            capacity: 0,
        }
    }

    fn with_capacity(capacity: usize) -> Self {
        if capacity == 0 {
            return Self::new();
        }

        let layout = Layout::array::<T>(capacity).unwrap();

        let ptr = unsafe {
            let ptr = alloc(layout) as *mut T;
            NonNull::new(ptr).expect("allocation failed")
        };

        return Self {
            ptr: ptr,
            len: 0,
            capacity: capacity,
        };
    }

    fn push(&mut self, value: T) {
        if self.len == self.capacity {
            self.grow();
        }

        unsafe {
            ptr::write(self.ptr.as_ptr().add(self.len), value);
        }

        self.len += 1;
    }

    fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }

        self.len -= 1;
        unsafe {
            return Some(ptr::read(self.ptr.as_ptr().add(self.len)));
        }
    }

    fn get(&self, index: usize) -> Option<&T> {
        if index < self.len {
            unsafe {
                return Some(&*self.ptr.as_ptr().add(index));
            }
        }

        return None;
    }

    fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        if index < self.len {
            unsafe {
                return Some(&mut *self.ptr.as_ptr().add(index));
            }
        }

        return None;
    }

    fn grow(&mut self) {
        let new_capacity;
        if self.capacity == 0 {
            new_capacity = 1;
        } else {
            new_capacity = self.capacity * 2;
        }

        let new_layout = Layout::array::<T>(new_capacity).unwrap();

        let new_ptr = if self.capacity == 0 {
            unsafe {
                let new_ptr = alloc(new_layout) as *mut T;
                NonNull::new(new_ptr).expect("allocation failed")
            }
        } else {
            let old_layout = Layout::array::<T>(self.capacity).unwrap();

            unsafe {
                let new_ptr =
                    realloc(self.ptr.as_ptr() as *mut u8, old_layout, new_layout.size()) as *mut T;
                NonNull::new(new_ptr).expect("reallocation failed")
            }
        };

        self.ptr = new_ptr;
        self.capacity = new_capacity;
    }

    fn iter<'a>(&'a self) -> MyIter<'a, T> {
        unsafe {
            MyIter {
                ptr: self.ptr.as_ptr(),
                end: self.ptr.as_ptr().add(self.len),
                _marker: PhantomData,
            }
        }
    }
}

impl<T> Index<usize> for MyVec<T> {
    type Output = T;

    fn index(&self, index: usize) -> &T {
        self.get(index).expect("index out of bounds")
    }
}

impl<T> IndexMut<usize> for MyVec<T> {
    fn index_mut(&mut self, index: usize) -> &mut T {
        self.get_mut(index).expect("index out of bounds")
    }
}

impl<T> Drop for MyVec<T> {
    fn drop(&mut self) {
        while self.pop().is_some() {}

        if self.capacity != 0 {
            let layout = Layout::array::<T>(self.capacity).unwrap();
            unsafe {
                dealloc(self.ptr.as_ptr() as *mut u8, layout);
            }
        }
    }
}

impl<T: Debug> Debug for MyVec<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let mut list = f.debug_list();

        for i in 0..self.len {
            unsafe {
                list.entry(&*self.ptr.as_ptr().add(i));
            }
        }

        list.finish()
    }
}

fn main() {
    let mut myvec1 = MyVec::new();
    let mut myvec2 = MyVec::with_capacity(5);
    let mut myvec3 = MyVec::new();

    myvec1.push("hello".to_string());
    myvec1.push("houssem".to_string());
    myvec1.pop();
    myvec1.push("my name is".to_string());
    myvec1.push("houssem".to_string());

    myvec2.push(1);
    myvec2.push(2);
    myvec2.push(3);

    myvec3.push("hello".to_string());
    myvec3.push("houssem".to_string());

    let mut counter = 0;

    let mut iter1 = myvec1.iter();
    let results = myvec2.iter().map(|x| x * 10).collect();
    let results3 = myvec3
        .iter()
        .filter(|_x| {
            let result = counter % 2 == 0;
            counter += 1;
            result
        })
        .collect();

    while let Some(item) = iter1.next() {
        println!("{}", item);
    }

    let item = myvec2[1];
    println!("item at index 1: {}", item);

    myvec2[1] = 99;

    if let Some(item) = myvec2.get(3) {
        println!("item at index 3: {}", item);
    } else {
        println!("nothing at index 3");
    }

    println!("myvec1: {:?}", myvec1);
    println!("myvec2: {:?}", myvec2);
    println!("resutls: {:?}", results);
    println!("resutls3: {:?}", results3);
}
