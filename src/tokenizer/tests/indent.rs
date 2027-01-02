use std::sync::{Arc, RwLock};
use crate::tokenizer::types::line::Line;
use crate::tokenizer::tokenizer::readTokens;
// =================================================================================================

// todo desk
#[test]
fn indentHierarchy() -> () 
{
  let buffer: Vec<u8> = b"a\n  b\n    c\n".to_vec();
  let result: Vec< Arc<RwLock<Line>> > = readTokens(&buffer, 0).0;

  //
  #[cfg(not(feature = "analyzer"))]
  assert_eq!(result.len(), 3, "3 корневые линии.");
  #[cfg(feature = "analyzer")]
  assert_eq!(result.len(), 3, "3 корневые линии (вложения не выполняются).");

}
// =================================================================================================

// todo desk
#[test]
fn indentReset() -> () 
{
  let buffer: Vec<u8> = b"a\n  b\nc\n  d\n".to_vec();
  let result: Vec< Arc<RwLock<Line>> > = readTokens(&buffer, 0).0;

  //
  #[cfg(not(feature = "analyzer"))]
  assert_eq!(result.len(), 4, "4 корневые линии.");
  #[cfg(feature = "analyzer")]
  assert_eq!(result.len(), 4, "4 корневые линии (вложения не выполняются).");
}

// =================================================================================================
