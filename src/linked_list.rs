use std::cmp::Ordering;
use std::fmt::{self, Debug};
use std::hash::{Hash, Hasher};
use std::{marker::PhantomData, ptr::NonNull};

pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    _marker: PhantomData<T>,
}

struct Node<T> {
    next: Option<NonNull<Node<T>>>,
    prev: Option<NonNull<Node<T>>>,
    value: T,
}

pub struct Iter<'a, T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    _marker: PhantomData<&'a T>,
}

pub struct IterMut<'a, T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    _marker: PhantomData<&'a T>,
}

pub struct IntoIter<T>(LinkedList<T>);

pub struct CursorMut<'a, T> {
    linked_list: &'a mut LinkedList<T>,
    current: Option<NonNull<Node<T>>>,
    index: Option<usize>,
}

impl<T> LinkedList<T> {
    pub fn new() -> Self {
        LinkedList {
            head: None,
            tail: None,
            len: 0,
            _marker: PhantomData,
        }
    }

    pub fn push_front(&mut self, value: T) {
        unsafe {
            let new_node = NonNull::new_unchecked(Box::into_raw(Box::new(Node {
                next: None,
                prev: None,
                value,
            })));

            if let Some(node) = self.head {
                (*node.as_ptr()).prev = Some(new_node);
                (*new_node.as_ptr()).next = Some(node);
            } else {
                self.tail = Some(new_node);
            }

            self.head = Some(new_node);
            self.len += 1;
        }
    }

    pub fn push_back(&mut self, value: T) {
        unsafe {
            let new_node = NonNull::new_unchecked(Box::into_raw(Box::new(Node {
                next: None,
                prev: None,
                value,
            })));

            if let Some(node) = self.tail {
                (*node.as_ptr()).next = Some(new_node);
                (*new_node.as_ptr()).prev = Some(node);
            } else {
                self.head = Some(new_node);
            }

            self.tail = Some(new_node);
            self.len += 1;
        }
    }

    pub fn pop_front(&mut self) -> Option<T> {
        unsafe {
            self.head.map(|node| {
                if (*node.as_ptr()).next.is_some() {
                    (*(*node.as_ptr()).next.unwrap().as_ptr()).prev = None;
                } else {
                    self.tail = None;
                }

                self.head = (*node.as_ptr()).next;
                self.len -= 1;
                Box::from_raw(node.as_ptr()).value
            })
        }
    }

    pub fn pop_back(&mut self) -> Option<T> {
        unsafe {
            self.tail.map(|node| {
                if (*node.as_ptr()).prev.is_some() {
                    (*(*node.as_ptr()).prev.unwrap().as_ptr()).next = None;
                } else {
                    self.head = None;
                }

                self.tail = (*node.as_ptr()).prev;
                self.len -= 1;
                Box::from_raw(node.as_ptr()).value
            })
        }
    }

    pub fn head(&self) -> Option<&T> {
        unsafe { self.head.map(|node| &(*node.as_ptr()).value) }
    }

    pub fn head_mut(&self) -> Option<&mut T> {
        unsafe { self.head.map(|node| &mut (*node.as_ptr()).value) }
    }

    pub fn tail(&self) -> Option<&T> {
        unsafe { self.tail.map(|node| &(*node.as_ptr()).value) }
    }

    pub fn tail_mut(&self) -> Option<&mut T> {
        unsafe { self.tail.map(|node| &mut (*node.as_ptr()).value) }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn clear(&mut self) {
        while self.pop_front().is_some() {}
    }

    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            head: self.head,
            tail: self.tail,
            len: self.len,
            _marker: PhantomData,
        }
    }

    pub fn iter_mut(&mut self) -> IterMut<'_, T> {
        IterMut {
            head: self.head,
            tail: self.tail,
            len: self.len,
            _marker: PhantomData,
        }
    }

    pub fn cursor_mut(&mut self) -> CursorMut<'_, T> {
        CursorMut {
            linked_list: self,
            current: None,
            index: None,
        }
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        while self.pop_front().is_some() {}
    }
}

impl<T> Default for LinkedList<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Clone> Clone for LinkedList<T> {
    fn clone(&self) -> Self {
        let mut cloned_linked_list = Self::new();
        for node in self {
            cloned_linked_list.push_back(node.clone());
        }

        cloned_linked_list
    }
}

impl<T> Extend<T> for LinkedList<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        for node in iter {
            self.push_back(node);
        }
    }
}

impl<T> FromIterator<T> for LinkedList<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut linked_list = Self::new();
        linked_list.extend(iter);
        linked_list
    }
}

impl<T: Debug> Debug for LinkedList<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self).finish()
    }
}

impl<T: PartialEq> PartialEq for LinkedList<T> {
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len() && self.iter().eq(other)
    }
}

impl<T: Eq> Eq for LinkedList<T> {}

impl<T: PartialOrd> PartialOrd for LinkedList<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.iter().partial_cmp(other)
    }
}

impl<T: Ord> Ord for LinkedList<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.iter().cmp(other)
    }
}

impl<T: Hash> Hash for LinkedList<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.len().hash(state);
        for item in self {
            item.hash(state);
        }
    }
}

impl<'a, T> IntoIterator for &'a LinkedList<T> {
    type IntoIter = Iter<'a, T>;
    type Item = &'a T;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;
    fn next(&mut self) -> Option<Self::Item> {
        unsafe {
            self.head.map(|node| {
                if self.len == 1 {
                    self.head = None;
                    self.tail = None;
                } else {
                    self.head = (*node.as_ptr()).next;
                }
                self.len -= 1;
                &(*node.as_ptr()).value
            })
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.len, Some(self.len))
    }
}

impl<'a, T> ExactSizeIterator for Iter<'a, T> {
    fn len(&self) -> usize {
        self.len
    }
}

impl<'a, T> DoubleEndedIterator for Iter<'a, T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        unsafe {
            self.tail.map(|node| {
                if self.len == 1 {
                    self.head = None;
                    self.tail = None;
                } else {
                    self.tail = (*node.as_ptr()).prev;
                }
                self.len -= 1;
                &(*node.as_ptr()).value
            })
        }
    }
}

impl<'a, T> IntoIterator for &'a mut LinkedList<T> {
    type IntoIter = IterMut<'a, T>;
    type Item = &'a mut T;

    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

impl<'a, T> Iterator for IterMut<'a, T> {
    type Item = &'a mut T;
    fn next(&mut self) -> Option<Self::Item> {
        unsafe {
            self.head.map(|node| {
                if self.len == 1 {
                    self.head = None;
                    self.tail = None;
                } else {
                    self.head = (*node.as_ptr()).next;
                }
                self.len -= 1;
                &mut (*node.as_ptr()).value
            })
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.len, Some(self.len))
    }
}

impl<'a, T> ExactSizeIterator for IterMut<'a, T> {
    fn len(&self) -> usize {
        self.len
    }
}

impl<'a, T> DoubleEndedIterator for IterMut<'a, T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        unsafe {
            self.tail.map(|node| {
                if self.len == 1 {
                    self.head = None;
                    self.tail = None;
                } else {
                    self.tail = (*node.as_ptr()).prev;
                }
                self.len -= 1;
                &mut (*node.as_ptr()).value
            })
        }
    }
}

impl<T> IntoIterator for LinkedList<T> {
    type IntoIter = IntoIter<T>;
    type Item = T;

    fn into_iter(self) -> Self::IntoIter {
        IntoIter(self)
    }
}

impl<T> Iterator for IntoIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.pop_front()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.0.len, Some(self.0.len))
    }
}

impl<T> DoubleEndedIterator for IntoIter<T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.0.pop_back()
    }
}

impl<T> ExactSizeIterator for IntoIter<T> {
    fn len(&self) -> usize {
        self.0.len
    }
}

impl<'a, T> CursorMut<'a, T> {
    pub fn index(&self) -> Option<usize> {
        self.index
    }

    pub fn move_next(&mut self) {
        if let Some(current) = self.current {
            unsafe {
                self.current = (*current.as_ptr()).next;
            }

            if self.current.is_some() {
                *self.index.as_mut().unwrap() += 1;
            } else {
                self.index = None;
            }
        } else if self.linked_list.len != 0 {
            self.current = self.linked_list.head;
            self.index = Some(0);
        }
    }

    pub fn move_prev(&mut self) {
        if let Some(current) = self.current {
            unsafe {
                self.current = (*current.as_ptr()).prev;
            }

            if self.current.is_some() {
                *self.index.as_mut().unwrap() -= 1;
            } else {
                self.index = None;
            }
        } else if self.linked_list.len != 0 {
            self.current = self.linked_list.tail;
            self.index = Some(self.linked_list.len - 1);
        }
    }

    pub fn current(&mut self) -> Option<&mut T> {
        unsafe { self.current.map(|node| &mut (*node.as_ptr()).value) }
    }

    pub fn peek_next(&mut self) -> Option<&mut T> {
        unsafe {
            let next = if let Some(node) = self.current {
                (*node.as_ptr()).next
            } else {
                self.linked_list.head
            };

            next.map(|node| &mut (*node.as_ptr()).value)
        }
    }

    pub fn peek_prev(&mut self) -> Option<&mut T> {
        unsafe {
            let prev = if let Some(node) = self.current {
                (*node.as_ptr()).prev
            } else {
                self.linked_list.tail
            };

            prev.map(|node| &mut (*node.as_ptr()).value)
        }
    }

    pub fn split_before(&mut self) -> LinkedList<T> {
        if let Some(current) = self.current {
            unsafe {
                let mut ll = LinkedList::new();

                if self.index != Some(0) {
                    ll.len = self.index.unwrap();
                    ll.head = self.linked_list.head;
                    ll.tail = (*current.as_ptr()).prev;

                    (*current.as_ptr()).prev = None;
                    (*ll.tail.unwrap().as_ptr()).next = None;

                    self.linked_list.len -= ll.len;
                    self.linked_list.head = self.current;

                    self.index = Some(0);
                }

                ll
            }
        } else {
            std::mem::replace(self.linked_list, LinkedList::new())
        }
        /*if let Some(idx) = self.index {
            let mut new_linked_list = LinkedList::new();

            while new_linked_list.len < idx {
                new_linked_list.push_back(self.linked_list.pop_front().unwrap());
                *self.index.as_mut().unwrap() -= 1;
            }

            new_linked_list
        } else {
            std::mem::replace(self.linked_list, LinkedList::new())
        }*/
    }

    pub fn split_after(&mut self) -> LinkedList<T> {
        if let Some(current) = self.current {
            unsafe {
                let mut ll = LinkedList::new();

                if self.index != Some(self.linked_list.len - 1) {
                    ll.len = self.linked_list.len - (self.index.unwrap() + 1);
                    ll.head = (*current.as_ptr()).next;
                    ll.tail = self.linked_list.tail;

                    (*current.as_ptr()).next = None;
                    (*ll.head.unwrap().as_ptr()).prev = None;

                    self.linked_list.len -= ll.len;
                    self.linked_list.tail = self.current;
                }

                ll
            }
        } else {
            std::mem::replace(self.linked_list, LinkedList::new())
        }
        /*if let Some(idx) = self.index {
            let mut new_linked_list = LinkedList::new();
            let len = self.linked_list.len;

            while new_linked_list.len < len - (idx + 1) {
                new_linked_list.push_front(self.linked_list.pop_back().unwrap());
            }

            new_linked_list
        } else {
            std::mem::replace(self.linked_list, LinkedList::new())
        }*/
    }

    pub fn splice_before(&mut self, input: &mut LinkedList<T>) {
        if input.len != 0 {
            unsafe {
                self.linked_list.len += input.len;

                if self.linked_list.len == 0 {
                    self.linked_list.head = input.head;
                    self.linked_list.tail = input.tail;
                } else {
                    if let Some(current) = self.current {
                        if self.index != Some(0) {
                            (*input.tail.unwrap().as_ptr()).next = self.current;
                            (*input.head.unwrap().as_ptr()).prev = (*current.as_ptr()).prev;

                            (*(*current.as_ptr()).prev.unwrap().as_ptr()).next = input.head;
                            (*current.as_ptr()).prev = input.tail;

                            *self.index.as_mut().unwrap() += input.len;
                        } else {
                            (*input.tail.unwrap().as_ptr()).next = self.current;

                            (*current.as_ptr()).prev = input.tail;

                            self.linked_list.head = input.head;

                            *self.index.as_mut().unwrap() += input.len;
                        }
                    } else {
                        (*input.head.unwrap().as_ptr()).prev = self.linked_list.tail;

                        (*self.linked_list.tail.unwrap().as_ptr()).next = input.head;

                        self.linked_list.tail = input.tail;
                    }
                }

                input.head = None;
                input.tail = None;
                input.len = 0;
            }

            /*let mut split = self.split_before();
            while let Some(value) = split.pop_back() {
                input.push_front(value);
            }

            while let Some(value) = input.pop_back() {
                self.linked_list.push_front(value);
                if let Some(idx) = &mut self.index {
                    *idx += 1;
                } else {
                    self.index = None;
                }
            }*/
        }
    }

    pub fn splice_after(&mut self, input: &mut LinkedList<T>) {
        if input.len != 0 {
            unsafe {
                self.linked_list.len += input.len;

                if self.linked_list.len == 0 {
                    self.linked_list.head = input.head;
                    self.linked_list.tail = input.tail;
                } else {
                    if let Some(current) = self.current {
                        if self.index != Some(self.linked_list.len - 1) {
                            (*input.head.unwrap().as_ptr()).prev = self.current;
                            (*input.tail.unwrap().as_ptr()).next = (*current.as_ptr()).next;

                            (*(*current.as_ptr()).next.unwrap().as_ptr()).prev = input.tail;
                            (*current.as_ptr()).next = input.head;
                        } else {
                            (*input.head.unwrap().as_ptr()).prev = self.current;

                            (*current.as_ptr()).next = input.head;

                            self.linked_list.tail = input.tail;
                        }
                    } else {
                        (*input.tail.unwrap().as_ptr()).next = self.linked_list.head;

                        (*self.linked_list.head.unwrap().as_ptr()).prev = input.tail;

                        self.linked_list.head = input.head;
                    }
                }

                input.head = None;
                input.tail = None;
                input.len = 0;
            }

            /*let mut split = self.split_after();
            while let Some(value) = split.pop_front() {
                input.push_back(value);
            }

            while let Some(value) = input.pop_front() {
                self.linked_list.push_back(value);
            }*/
        }
    }
}

unsafe impl<T: Send> Send for LinkedList<T> {}
unsafe impl<T: Sync> Sync for LinkedList<T> {}

unsafe impl<'a, T: Send> Send for Iter<'a, T> {}
unsafe impl<'a, T: Sync> Sync for Iter<'a, T> {}

unsafe impl<'a, T: Send> Send for IterMut<'a, T> {}
unsafe impl<'a, T: Sync> Sync for IterMut<'a, T> {}
