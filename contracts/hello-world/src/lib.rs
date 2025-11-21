#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, Env, Symbol, symbol_short};

const FLEET_LOG: Symbol = symbol_short!("FLEETLOG");

#[contracttype]
#[derive(Clone)]
pub struct TripLog {
    pub trip_id: u64,
    pub vehicle_id: Symbol,
    pub driver: Symbol,
    pub start_time: u64,
    pub end_time: Option<u64>,
    pub distance_km: Option<u64>,
}

#[contract]
pub struct CryptoFleetLog;

#[contractimpl]
impl CryptoFleetLog {
    // Log the start of a trip
    pub fn start_trip(env: Env, trip_id: u64, vehicle_id: Symbol, driver: Symbol, start_time: u64) {
        let log = TripLog {
            trip_id,
            vehicle_id,
            driver,
            start_time,
            end_time: None,
            distance_km: None,
        };
        env.storage().instance().set(&trip_id, &log);
    }

    // Log the end of a trip with distance covered
    pub fn end_trip(env: Env, trip_id: u64, end_time: u64, distance_km: u64) {
        let mut log: TripLog = env.storage().instance().get(&trip_id).unwrap();
        log.end_time = Some(end_time);
        log.distance_km = Some(distance_km);
        env.storage().instance().set(&trip_id, &log);
    }

    // Retrieve trip log details by trip id
    pub fn get_trip_log(env: Env, trip_id: u64) -> Option<TripLog> {
        env.storage().instance().get(&trip_id)
    }
}
