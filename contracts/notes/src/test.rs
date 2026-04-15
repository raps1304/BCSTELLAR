#![cfg(test)]
use super::*;
use soroban_sdk::{Env, String};

#[test]
fn test_cinema_crud() {
    // 1. Setup Environment
    let env = Env::default();
    let contract_id = env.register_contract(None, CinemaTicketContract);
    let client = CinemaTicketContractClient::new(&env, &contract_id);

    // 2. Test Booking (Create)
    let movie = String::from_str(&env, "Spiderman");
    let seat = String::from_str(&env, "A1");
    
    let result = client.book_ticket(&movie, &seat, &50000);
    assert_eq!(result, String::from_str(&env, "Berhasil: Tiket telah dipesan!"));

    // 3. Test Read
    let all_tickets = client.get_all_tickets();
    assert_eq!(all_tickets.len(), 1);
    
    let ticket_id = all_tickets.get(0).unwrap().id;

    // 4. Test Duplicate Seat (Gagal)
    let result_fail = client.book_ticket(&movie, &seat, &50000);
    assert_eq!(result_fail, String::from_str(&env, "Gagal: Kursi sudah terisi!"));

    // 5. Test Cancel (Delete)
    let cancel_res = client.cancel_ticket(&ticket_id);
    assert_eq!(cancel_res, String::from_str(&env, "Berhasil: Tiket dibatalkan"));

    // Pastikan data kosong kembali
    assert_eq!(client.get_all_tickets().len(), 0);
}