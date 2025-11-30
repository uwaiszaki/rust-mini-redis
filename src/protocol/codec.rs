use tokio_util::codec::{Decoder, Encoder};
use bytes::{BytesMut, Buf, BufMut};

use super::{RespError};
use crate::types::RespValue;

#[cfg(test)]
use bytes::Bytes;

pub struct RespCodec {}

impl Decoder for RespCodec {
    type Item = RespValue;
    type Error = RespError;

    fn decode(&mut self, src: &mut BytesMut) -> Result<Option<Self::Item>, Self::Error> {
        process_element(src)
    }
}

impl Encoder<RespValue> for RespCodec {
    type Error = RespError;

    fn encode(&mut self, item: RespValue, dst: &mut BytesMut) -> Result<(), Self::Error> {
        encode_resp_value(&item, dst);
        Ok(())
    }
}

fn encode_resp_value(value: &RespValue, dst: &mut BytesMut) {
    match value {
        RespValue::SimpleString(s) => {
            dst.put_u8(b'+');
            dst.extend_from_slice(s.as_ref());
            dst.extend_from_slice(b"\r\n");
        }
        RespValue::Error(e) => {
            dst.put_u8(b'-');
            dst.extend_from_slice(e.as_ref());
            dst.extend_from_slice(b"\r\n");
        }
        RespValue::Integer(n) => {
            dst.put_u8(b':');
            dst.extend_from_slice(n.to_string().as_bytes());
            dst.extend_from_slice(b"\r\n");
        }
        RespValue::BulkString(Some(s)) => {
            dst.put_u8(b'$');
            dst.extend_from_slice(s.len().to_string().as_bytes());
            dst.extend_from_slice(b"\r\n");
            dst.extend_from_slice(s.as_ref());
            dst.extend_from_slice(b"\r\n");
        }
        RespValue::BulkString(None) | RespValue::Null => {
            dst.extend_from_slice(b"$-1\r\n");
        }
        RespValue::Array(Some(items)) => {
            dst.put_u8(b'*');
            dst.extend_from_slice(items.len().to_string().as_bytes());
            dst.extend_from_slice(b"\r\n");
            for item in items {
                encode_resp_value(item, dst);
            }
        }
        RespValue::Array(None) => {
            dst.extend_from_slice(b"*-1\r\n");
        }
    }
}

pub fn process_element(src: &mut BytesMut) -> Result<Option<RespValue>, RespError> {
    if src.is_empty() {
        return Ok(None);
    }
    dbg!(&String::from_utf8_lossy(&src[..]));

    let identifier = src[0];
    src.advance(1);
    match identifier {
        b'+' => process_simple_string(src),
        b'-' => process_error(src),
        b':' => process_integer(src),
        b'$' => process_bulk_string(src),
        b'*' => process_array(src),
        _ => Err(RespError::InvalidIdentifier)
    }
}

pub fn read_line(src: &mut BytesMut) -> Option<BytesMut> {
    let Some(line_end_pos) = src.windows(2).position(|window| -> bool { window == b"\r\n" } ) else {
        return None;
    };

    dbg!(&line_end_pos);
    let res = Some(src.split_to(line_end_pos));
    src.advance(2); // To move cursor pass /r/n

    res
}

pub fn process_simple_string(src: &mut BytesMut) -> Result<Option<RespValue>, RespError> {
    let Some(line) = read_line(src) else {
        return Ok(None);
    };

    let resp_data = RespValue::SimpleString(line.freeze());
    Ok(Some(resp_data))
}

pub fn process_error(src: &mut BytesMut) -> Result<Option<RespValue>, RespError> {
    let Some(line) = read_line(src) else {
        return Ok(None);
    };

    let resp_data = RespValue::Error(line.freeze());
    Ok(Some(resp_data))
}

pub fn process_integer(src: &mut BytesMut) -> Result<Option<RespValue>, RespError> {
    dbg!(&String::from_utf8_lossy(&src[..]));
    let Some(line) = read_line(src) else {
        return Ok(None);
    };
    dbg!(&String::from_utf8_lossy(&line[..]));

    // Use zerocopy conversion to str instead of using String
    let value = std::str::from_utf8(&line)
        .map_err(|_| RespError::InvalidData)?
        .parse::<i64>().map_err(|_| RespError::InvalidData)?;

    let resp_data = RespValue::Integer(value);
    Ok(Some(resp_data))
}

pub fn process_bulk_string(src: &mut BytesMut) -> Result<Option<RespValue>, RespError> {
    dbg!(&String::from_utf8_lossy(&src[..]));
    let Some(RespValue::Integer(str_len)) = process_integer(src)? else {
        return Ok(None)
    };
    dbg!(&str_len);
    if str_len == -1 {
        return Ok(Some(RespValue::BulkString(None)));
    }
    if str_len < 0 {
        return Err(RespError::InvalidData);
    }
    if str_len + 2 > src.len() as i64 {
        return Ok(None);
    }

    let bulk_str = src.split_to(str_len as usize);
    src.advance(2); // To move cursor pass /r/n
    dbg!(&String::from_utf8_lossy(&src[..]));
    Ok(Some(RespValue::BulkString(Some(bulk_str.freeze()))))
}

pub fn process_array(src: &mut BytesMut) -> Result<Option<RespValue>, RespError> {
    let Some(RespValue::Integer(arr_len)) = process_integer(src)? else {
        return Ok(None)
    };

    match arr_len {
        -1 => return Ok(Some(RespValue::Array(None))),
        0 => return Ok(Some(RespValue::Array(Some(vec![])))),
        n if n < 0 => return Err(RespError::InvalidData),
        _ => {}
    }

    let mut elements: Vec<RespValue> = Vec::with_capacity(arr_len as usize);

    for _ in 0..arr_len {
        let Some(element) = process_element(src)? else {
            return Ok(None);
        };
        elements.push(element);
    }

    Ok(Some(RespValue::Array(Some(elements))))
}

#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn test_read_line() {
        let mut src = BytesMut::with_capacity(20);

        src.extend_from_slice(b"Hello ");

        let line = read_line(&mut src);
        assert_eq!(line, None);

        src.extend_from_slice(b"\r\nWorld");
        let line = read_line(&mut src).expect("Should return a valid line");
        assert_eq!(&line[..], b"Hello ");
    }

    #[test]
    fn test_simple_string() {
        let mut src = BytesMut::with_capacity(20);

        src.extend_from_slice(b"Hello ");

        let line = process_simple_string(&mut src);
        matches!(line, Ok(None));

        src.extend(b"World \r\n");
        let line = process_simple_string(&mut src)
                                .expect("Should return a Ok Result")
                                .expect("Should Return Some Option");

        assert_eq!(line, RespValue::SimpleString(Bytes::from(&b"Hello World "[..])));
    }

    #[test]
    fn test_process_element_empty() {
        let mut src: BytesMut = BytesMut::with_capacity(10);
        let res = process_element(&mut src).expect("Must return Ok");
        assert!(res.is_none());
    }

    #[test]
    fn test_process_element_simple_string() {
        let mut src = BytesMut::from("+OK\r\n");
        let res = process_element(&mut src)
            .expect("Should not error")
            .expect("Should return Some");
        
        assert_eq!(res, RespValue::SimpleString(Bytes::from("OK")));
        assert!(src.is_empty(), "Buffer should be consumed");
    }

    #[test]
    fn test_process_element_simple_string_incomplete() {
        let mut src = BytesMut::from("+OK");
        let res = process_element(&mut src).expect("Should not error");
        assert!(res.is_none(), "Expected None for incomplete data");
    }

    #[test]
    fn test_process_element_error() {
        let mut src = BytesMut::from("-ERR unknown command\r\n");
        let res = process_element(&mut src)
            .expect("Should not error")
            .expect("Should return Some");
        
        assert_eq!(res, RespValue::Error(Bytes::from("ERR unknown command")));
        assert!(src.is_empty());
    }

    #[test]
    fn test_process_element_error_incomplete() {
        let mut src = BytesMut::from("-ERR");
        let res = process_element(&mut src).expect("Should not error");
        assert!(res.is_none());
    }

    #[test]
    fn test_process_element_integer_positive() {
        let mut src = BytesMut::from(":42\r\n");
        let res = process_element(&mut src)
            .expect("Should not error")
            .expect("Should return Some");
        
        assert_eq!(res, RespValue::Integer(42));
        assert!(src.is_empty());
    }

    #[test]
    fn test_process_element_integer_negative() {
        let mut src = BytesMut::from(":-100\r\n");
        let res = process_element(&mut src)
            .expect("Should not error")
            .expect("Should return Some");
        
        assert_eq!(res, RespValue::Integer(-100));
    }

    #[test]
    fn test_process_element_integer_zero() {
        let mut src = BytesMut::from(":0\r\n");
        let res = process_element(&mut src)
            .expect("Should not error")
            .expect("Should return Some");
        
        assert_eq!(res, RespValue::Integer(0));
    }

    #[test]
    fn test_process_element_integer_incomplete() {
        let mut src = BytesMut::from(":42");
        let res = process_element(&mut src).expect("Should not error");
        assert!(res.is_none());
    }

    #[test]
    fn test_process_element_bulk_string() {
        let mut src = BytesMut::from("$5\r\nhello\r\n");
        let res = process_element(&mut src)
            .expect("Should not error")
            .expect("Should return Some");

        assert_eq!(
            res,
            RespValue::BulkString(Some(Bytes::from("hello")))
        );
        assert!(src.is_empty());
    }

    #[test]
    fn test_process_element_bulk_string_empty() {
        let mut src = BytesMut::from("$0\r\n\r\n");
        let res = process_element(&mut src)
            .expect("Should not error")
            .expect("Should return Some");
        
        assert_eq!(
            res,
            RespValue::BulkString(Some(Bytes::new()))
        );
    }

    #[test]
    fn test_process_element_bulk_string_null() {
        let mut src = BytesMut::from("$-1\r\n");
        let res = process_element(&mut src)
            .expect("Should not error")
            .expect("Should return Some");
        
        assert_eq!(res, RespValue::BulkString(None));
    }

    #[test]
    fn test_process_element_bulk_string_with_crlf() {
        let mut src = BytesMut::from("$12\r\nHello\r\nWorld\r\n");
        let res = process_element(&mut src)
            .expect("Should not error")
            .expect("Should return Some");
        
        assert_eq!(
            res,
            RespValue::BulkString(Some(Bytes::from("Hello\r\nWorld")))
        );
    }

    #[test]
    fn test_process_element_bulk_string_incomplete_length() {
        let mut src = BytesMut::from("$5");
        let res = process_element(&mut src).expect("Should not error");
        assert!(res.is_none());
    }

    #[test]
    fn test_process_element_bulk_string_incomplete_data() {
        let mut src = BytesMut::from("$5\r\nhel");
        let res = process_element(&mut src).expect("Should not error");
        assert!(res.is_none());
    }

    #[test]
    fn test_process_element_array_empty() {
        let mut src = BytesMut::from("*0\r\n");
        let res = process_element(&mut src)
            .expect("Should not error")
            .expect("Should return Some");
        
        assert!(matches!(res, RespValue::Array(Some(ref v)) if v.is_empty()));
    }

    #[test]
    fn test_process_element_array_integers() {
        let mut src = BytesMut::from("*3\r\n:1\r\n:2\r\n:3\r\n");
        let res = process_element(&mut src)
            .expect("Should not error")
            .expect("Should return Some");
        
        match res {
            RespValue::Array(Some(items)) => {
                assert_eq!(items.len(), 3);
                assert_eq!(items[0], RespValue::Integer(1));
                assert_eq!(items[1], RespValue::Integer(2));
                assert_eq!(items[2], RespValue::Integer(3));
                assert!(src.is_empty());
            }
            _ => panic!("Expected array"),
        }
    }

    #[test]
    fn test_process_element_array_mixed() {
        let mut src = BytesMut::from("*3\r\n$3\r\nfoo\r\n:42\r\n+OK\r\n");
        let res = process_element(&mut src)
            .expect("Should not error")
            .expect("Should return Some");
        
        match res {
            RespValue::Array(Some(items)) => {
                assert_eq!(items.len(), 3);
                assert_eq!(items[0], RespValue::BulkString(Some(Bytes::from("foo"))));
                assert_eq!(items[1], RespValue::Integer(42));
                assert_eq!(items[2], RespValue::SimpleString(Bytes::from("OK")));
            }
            _ => panic!("Expected array"),
        }
    }

    #[test]
    fn test_process_element_array_incomplete_count() {
        let mut src = BytesMut::from("*3");
        let res = process_element(&mut src).expect("Should not error");
        assert!(res.is_none());
    }

    #[test]
    fn test_process_element_array_incomplete_elements() {
        let mut src = BytesMut::from("*3\r\n:1\r\n:2");
        let res = process_element(&mut src).expect("Should not error");
        assert!(res.is_none());
    }

    #[test]
    fn test_process_element_array_nested() {
        let mut src = BytesMut::from("*2\r\n*1\r\n:1\r\n*2\r\n:2\r\n:3\r\n");
        let res = process_element(&mut src)
            .expect("Should not error")
            .expect("Should return Some");
        
        match res {
            RespValue::Array(Some(items)) => {
                assert_eq!(items.len(), 2);
                assert!(matches!(items[0], RespValue::Array(Some(_))));
                assert!(matches!(items[1], RespValue::Array(Some(_))));
            }
            _ => panic!("Expected array"),
        }
    }

    #[test]
    fn test_process_element_invalid_identifier() {
        let mut src = BytesMut::from("X123\r\n");
        let res = process_element(&mut src);
        assert!(res.is_err(), "Should error on invalid identifier");
    }

    #[test]
    fn test_process_element_multiple_messages() {
        let mut src = BytesMut::from("+OK\r\n:42\r\n");
        
        // First message
        let res1 = process_element(&mut src)
            .expect("Should not error")
            .expect("Should return Some");
        assert_eq!(res1, RespValue::SimpleString(Bytes::from("OK")));
        
        // Second message
        let res2 = process_element(&mut src)
            .expect("Should not error")
            .expect("Should return Some");
        assert_eq!(res2, RespValue::Integer(42));
        
        assert!(src.is_empty());
    }

    #[test]
    fn test_process_element_redis_get_command() {
        // Real Redis GET command: *2\r\n$3\r\nGET\r\n$3\r\nkey\r\n
        let mut src = BytesMut::from("*2\r\n$3\r\nGET\r\n$3\r\nkey\r\n");
        let res = process_element(&mut src)
            .expect("Should not error")
            .expect("Should return Some");
        
        match res {
            RespValue::Array(Some(items)) => {
                assert_eq!(items.len(), 2);
                assert_eq!(items[0], RespValue::BulkString(Some(Bytes::from("GET"))));
                assert_eq!(items[1], RespValue::BulkString(Some(Bytes::from("key"))));
            }
            _ => panic!("Expected array"),
        }
    }
}