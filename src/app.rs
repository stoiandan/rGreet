use std::net::Ipv4Addr;

use iced::Element;
use iced::widget::{Column, row, text};


#[derive(Clone, Copy)]
pub enum Message {
    
}

pub struct RGreet {
    pub hosts: Vec<Host>
}




struct Host {
    pub hostname: String,
    pub ip: Ipv4Addr
}


impl RGreet {

    pub fn boot() -> Self {
        RGreet { hosts: vec![Host {hostname: String::from("Dan"), ip: Ipv4Addr::LOCALHOST}] }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let hosts = self.hosts.iter().map(|host| {
            row![
                text(host.hostname.to_string()),
                text(host.ip.to_string())
            ].spacing(15).into()
        });

        Column::with_children(hosts).into()
    }

    pub fn update(&mut self, message: Message) {
    }
}