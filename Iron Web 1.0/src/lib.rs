#[cfg(feature = "encoder")]
pub mod context;
#[cfg(feature = "encoder")]
pub mod embedding;
#[cfg(feature = "encoder")]
pub mod evaluation;
pub mod graph;
#[cfg(feature = "encoder")]
pub mod locomo;
pub mod paths;
pub mod retrieval;
pub mod storage;

const DIM: usize = 384;

#[cfg(all(test, feature = "encoder"))]
mod tests;
