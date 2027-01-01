//! Two fixed request/reply scenarios on the feature-private native gate.

use super::{call, call_record, exit, expect_status, yield_peer};

const submit_request: u64 = 10;
const take_request: u64 = 11;
const submit_reply: u64 = 12;
const take_reply: u64 = 13;
const bytes: usize = 8;
const request: [u8; bytes] = [0, 0x51, 0x80, 0xff, 0x10, 0xa5, 0, 0x43];
const response: [u8; bytes] = [0xff, 0x52, 0, 0x81, 0x10, 0x5a, 0xff, 0];
const sentinel: [u8; bytes] = [0x5a; bytes];
const first_correlation: u64 = 1;

fn rejected(reply: call_record, status: u64) {
    let reply = expect_status(reply, status);
    assert_eq!(reply.returned_sequence, 0);
    assert_eq!(reply.returned_length, 0);
}

fn accepted(reply: call_record, correlation: u64) -> u64 {
    let reply = expect_status(reply, 0);
    assert_eq!(reply.returned_sequence, correlation);
    assert_eq!(reply.returned_length, bytes as u64);
    reply.returned_sequence
}

fn requester(scenario: u64) -> ! {
    if scenario == 0 {
        rejected(call(submit_reply, 0, 0, bytes, first_correlation), 2);
        rejected(call(submit_request, 0, 0, bytes, 0), 3);
    }
    let correlation = accepted(
        call(submit_request, 0, request.as_ptr() as u64, bytes, 0),
        first_correlation,
    );
    if scenario == 1 {
        exit();
    }
    rejected(call(submit_request, 0, 0, bytes, 0), 1);
    let mut received = sentinel;
    let address = received.as_mut_ptr() as u64;
    rejected(call(take_reply, 0, address, bytes, 0), 1);
    assert_eq!(received, sentinel);
    yield_peer();
    rejected(call(take_reply, 0, address, bytes - 1, 0), 4);
    assert_eq!(received, sentinel);
    accepted(call(take_reply, 0, address, bytes, 0), correlation);
    assert_eq!(received, response);
    exit()
}

fn service(scenario: u64) -> ! {
    let mut received = sentinel;
    let address = received.as_mut_ptr() as u64;
    if scenario == 1 {
        rejected(call(take_request, 0, address, bytes, 0), 5);
        assert_eq!(received, sentinel);
        rejected(
            call(
                submit_reply,
                0,
                response.as_ptr() as u64,
                bytes,
                first_correlation,
            ),
            5,
        );
        exit();
    }
    rejected(call(take_reply, 0, 0, bytes, 0), 2);
    rejected(call(take_request, 0, address, bytes - 1, 0), 4);
    assert_eq!(received, sentinel);
    rejected(call(take_request, 0, 0, bytes, 0), 3);
    let correlation = accepted(call(take_request, 0, address, bytes, 0), first_correlation);
    assert_eq!(received, request);
    rejected(call(submit_reply, 0, 0, bytes, correlation + 1), 4);
    accepted(
        call(
            submit_reply,
            0,
            response.as_ptr() as u64,
            bytes,
            correlation,
        ),
        correlation,
    );
    yield_peer();
    exit()
}

pub(super) fn run(role: u64, scenario: u64) -> ! {
    if role == 0 {
        requester(scenario)
    } else {
        service(scenario)
    }
}
