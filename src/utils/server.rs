pub struct Server {
    region: Region,
    number: u16,
}

pub enum Region {
    AS,
    NA,
    EU
}