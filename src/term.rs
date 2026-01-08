use crate::tagset::Tag;

pub trait Term {}

impl Term for (Tag, Tag) {}
impl Term for (Tag, Tag, Tag) {}
