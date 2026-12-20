use crate::command::Response;

pub fn response_to_string(response: &Response) -> String {
    match response {
        Response::SimpleString(value) => value.to_string(),
        Response::BulkString(value) => value.to_string(),
        Response::Integer(value) => value.to_string(),
        Response::Nil => "Nil".to_string(),
        Response::Error(value) => value.to_string(),
    }
}
