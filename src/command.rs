pub enum Command {
    Set(String, String),
    Get(String),
    Delete(String),
    Exists(String),
    Ping,
}

pub enum Response {
    SimpleString(String),
    BulkString(String),
    Integer(i64),
    Nil,
    Error(String),
}
