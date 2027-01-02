use std::sync::{Arc, RwLock, RwLockReadGuard};
use crate::tokenizer::types::line::Line;
use crate::tokenizer::types::token::Token;
use crate::tokenizer::types::tokenType::TokenType;
use crate::tokenizer::tokenizer::readTokens;
use crate::tokenizer::testing::code;
// =================================================================================================

// todo desk
#[test]
fn commentRemoval() -> ()
{
  // todo Хороший пример, тут табуляция ниже станет и `= 20` видно будет.
  //  Также вроде как есть закрытие комментариев? что-то вроде `;`
  /*
# comment
 comment
 comment
a -> UInt
println(10) # comment
 comment
    comment
  comment
	= 20

println(a())
  */
  
  //let buffer: Vec<u8> =
  //let result: Vec<Arc<RwLock<Line>>> = readTokens(&buffer, 0, None).0;

  #[cfg(not(feature = "analyzer"))]
  {
    //
  }

  #[cfg(feature = "analyzer")]
  {
    // Analyzer сохраняет комментарии.
  }
}

// =================================================================================================

// todo desk
#[test]
fn fullCommentLine() -> ()
{
  let buffer: Vec<u8> = b"# only comment\n".to_vec();
  let result: Vec< Arc<RwLock<Line>> > = readTokens(&buffer, 0).0;

  //
  #[cfg(feature = "analyzer")]
  assert_eq!(result.len(), 1, "1 разделитель.");

  //
  #[cfg(not(feature = "analyzer"))]
  assert_eq!(result.len(), 0, "Пустой результат.");
  #[cfg(feature = "analyzer")]
  {
    let guard: RwLockReadGuard<Line> = result[0].read().unwrap();
    assert!(guard.tokens.is_some(), "Линия сохранена.");
  }
}

// =================================================================================================

// todo desk
#[test]
fn complexBlock() -> ()
{
  let buffer: Vec<u8> = code!(r#"
    a
      10
    type(a)
    # test comment
    mut(a)
  "#);
  let result: Vec< Arc<RwLock<Line>> > = readTokens(&buffer, 0).0;

  //
  #[cfg(not(feature = "analyzer"))]
  assert_eq!(result.len(), 4); // a, 10, type(a), mut(a)
  #[cfg(feature = "analyzer")]
  assert_eq!(result.len(), 5); // a, 10, type(a), # comment, mut(a)

  //
  #[cfg(not(feature = "analyzer"))]
  {
    //
    let line: RwLockReadGuard<Line> = result[1].read().unwrap();
    let lineTokens: &Vec<Token> = line.tokens.as_ref().expect("Токены линии.");
    assert_eq!(lineTokens[0].getDataType().to_string(), TokenType::UInt.to_string());
  }

  //
  #[cfg(feature = "analyzer")]
  {
    // При анализаторе линии плоские (нет вложенности).
    //
    // Вторая корневая линия (индекс 1) — это "10".
    //
    let line: RwLockReadGuard<Line> = result[1].read().unwrap();
    let lineTokens: &Vec<Token> = line.tokens.as_ref().expect("Токены линии");
    assert_eq!(lineTokens[0].getDataType().to_string(), TokenType::UInt.to_string());

    // Проверяем остальные линии для уверенности.
    let line: RwLockReadGuard<Line> = result[2].read().unwrap();
    let lineTokens: &Vec<Token> = line.tokens.as_ref().unwrap();
    assert_eq!(lineTokens[0].getDataType().to_string(), TokenType::Word.to_string());
    assert_eq!(lineTokens[0].getData().toString().unwrap(), "type");

    // todo desc
    let line: RwLockReadGuard<Line> = result[3].read().unwrap();
    let lineTokens: &Vec<Token> = line.tokens.as_ref().unwrap();
    assert_eq!(lineTokens[0].getDataType().to_string(), TokenType::Comment.to_string());

    // todo desc
    let line: RwLockReadGuard<Line> = result[4].read().unwrap();
    let lineTokens: &Vec<Token> = line.tokens.as_ref().unwrap();
    assert_eq!(lineTokens[0].getDataType().to_string(), TokenType::Word.to_string());
    assert_eq!(lineTokens[0].getData().toString().unwrap(), "mut");
  }
}

// =================================================================================================
