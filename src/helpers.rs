use std::net::SocketAddr;

use rand::{Rng, seq::IndexedRandom};

pub fn random_number(min: usize, max: usize) -> usize {
    let mut rng = rand::rng();
    let mut res = rng.random_range(min..=max);
    while res > max || res < min {
        res = rng.random_range(min..=max);
    }
    res
}

pub const NUMERICS: [char; 10] = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9'];
pub const ALPHABETS: [char; 26] = [
    'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S',
    'T', 'U', 'V', 'W', 'X', 'Y', 'Z',
];
pub const ALPHABETS_LOWER: [char; 26] = [
    'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r', 's',
    't', 'u', 'v', 'w', 'x', 'y', 'z',
];
pub const SPECIAL_CHARS: [char; 10] = ['!', '@', '#', '$', '%', '^', '&', '*', '(', ')'];

pub fn random_string(min_length: usize, max_length: usize, seed_chars: &Vec<char>) -> String {
    let mut rng = rand::rng();
    let length = random_number(min_length, max_length);
    let mut random_string: String = (0..=length)
        .map(|_| *seed_chars.choose(&mut rng).unwrap_or(&' '))
        .collect();
    while random_string.contains(" ") {
        random_string = (0..=length)
            .map(|_| *seed_chars.choose(&mut rng).unwrap_or(&' '))
            .collect();
    }
    random_string
}

pub fn socket_addr_to_ipnet(addr: &SocketAddr) -> anyhow::Result<ipnet::IpNet> {
    let ipnet = match addr {
        SocketAddr::V4(v4) => ipnet::IpNet::V4(ipnet::Ipv4Net::new(*v4.ip(), 32)?),
        SocketAddr::V6(v6) => ipnet::IpNet::V6(ipnet::Ipv6Net::new(*v6.ip(), 128)?),
    };
    Ok(ipnet)
}
