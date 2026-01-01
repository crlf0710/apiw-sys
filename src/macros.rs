#![allow(unused_macros)]

macro_rules! removed_item {
    ($($i:item)*) => {};
}

macro_rules! undocumented_conceptual_item {
    ($($i:item)*) => {};
}

macro_rules! opt_inner_type {
    ($t:ty) => {
        <$t as $crate::helper::OptInner>::Inner
    };
}
