use bitvec::prelude::*;

use crate::component::MAX_COMPONENTS_COUNT;

pub type Signature = BitArr!(for MAX_COMPONENTS_COUNT);
