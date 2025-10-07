use dyn_clone::DynClone;
use std::fmt::Debug;

pub trait Operator: Debug + DynClone + 'static {
    fn is_logical(&self) -> bool;

    fn arity(&self) -> usize;
}
dyn_clone::clone_trait_object!(Operator);
