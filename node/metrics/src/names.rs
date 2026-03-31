// Copyright (c) 2019-2026 Provable Inc.
// This file is part of the snarkOS library.

// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at:

// http://www.apache.org/licenses/LICENSE-2.0

// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

pub(super) const COUNTER_NAMES: [&str; 7] = [
    bft::LEADERS_ELECTED,
    bft::LEADER_TIMEOUT,
    consensus::STALE_UNCONFIRMED_TRANSACTIONS,
    consensus::STALE_UNCONFIRMED_SOLUTIONS,
    tcp::BYTES_SENT,
    tcp::BYTES_RECEIVED,
    tcp::FAILURES,
];

pub(super) const GAUGE_NAMES: [&str; 28] = [
    bft::CONNECTED,
    bft::CONNECTED_STAKE,
    bft::CONNECTED_STAKE_WITH_MATCHING_SHA,
    bft::CONNECTING,
    bft::LAST_STORED_ROUND,
    bft::PROPOSAL_ROUND,
    bft::CERTIFIED_BATCHES,
    bft::HEIGHT,
    bft::LAST_COMMITTED_ROUND,
    bft::IS_SYNCED,
    blocks::SOLUTIONS,
    blocks::TRANSACTIONS,
    blocks::ACCEPTED_DEPLOY,
    blocks::ACCEPTED_EXECUTE,
    blocks::REJECTED_DEPLOY,
    blocks::REJECTED_EXECUTE,
    blocks::ABORTED_TRANSACTIONS,
    blocks::ABORTED_SOLUTIONS,
    blocks::PROOF_TARGET,
    blocks::COINBASE_TARGET,
    blocks::CUMULATIVE_PROOF_TARGET,
    consensus::COMMITTED_CERTIFICATES,
    consensus::UNCONFIRMED_SOLUTIONS,
    consensus::UNCONFIRMED_TRANSACTIONS,
    router::CONNECTED,
    router::CANDIDATE,
    router::RESTRICTED,
    tcp::TCP_TASKS,
];

pub(super) const HISTOGRAM_NAMES: [&str; 11] = [
    bft::COMMIT_ROUNDS_LATENCY,
    bft::COMMIT_LEADER_CERTIFICATE_LATENCY,
    bft::BATCH_CERTIFICATION_LATENCY,
    bft::PROPOSAL_BATCH_TRANSMISSIONS,
    bft::COMMIT_SUBDAG_CERTIFICATES,
    consensus::CERTIFICATE_COMMIT_LATENCY,
    consensus::BLOCK_LATENCY,
    consensus::BLOCK_LAG,
    consensus::PREPARE_ADVANCE_TO_NEXT_QUORUM_BLOCK_LATENCY,
    consensus::CHECK_NEXT_BLOCK_LATENCY,
    consensus::ADVANCE_TO_NEXT_BLOCK_LATENCY,
];

pub mod bft {
    pub const BATCH_CERTIFICATION_LATENCY: &str = "snarkos_bft_batch_certification_latency_secs";
    pub const COMMIT_LEADER_CERTIFICATE_LATENCY: &str = "snarkos_bft_commit_leader_certificate_latency_secs";
    // MISLEADING: Records time between leader_certificate_timer resets in update_to_next_round(),
    // which fires on every round advance -- not only on commits.
    pub const COMMIT_ROUNDS_LATENCY: &str = "snarkos_bft_commit_rounds_latency_secs";
    pub const CONNECTED: &str = "snarkos_bft_connected_total";
    pub const CONNECTED_STAKE: &str = "snarkos_bft_connected_stake_as_percentage";
    pub const CONNECTED_STAKE_WITH_MATCHING_SHA: &str = "snarkos_bft_connected_stake_with_matching_sha_as_percentage";
    pub const CONNECTING: &str = "snarkos_bft_connecting_total";
    pub const LAST_STORED_ROUND: &str = "snarkos_bft_last_stored_round";
    pub const LEADERS_ELECTED: &str = "snarkos_bft_leaders_elected_total";
    pub const PROPOSAL_ROUND: &str = "snarkos_bft_primary_proposal_round";
    pub const CERTIFIED_BATCHES: &str = "snarkos_bft_primary_certified_batches";
    pub const HEIGHT: &str = "snarkos_bft_height_total";
    pub const LAST_COMMITTED_ROUND: &str = "snarkos_bft_last_committed_round";
    pub const IS_SYNCED: &str = "snarkos_bft_is_synced";
    // Counts leader certificate timer expirations — signals consensus liveness issues.
    // Example: alert on rate(snarkos_bft_leader_timeout_total[5m]) > 0.1 for partition detection.
    pub const LEADER_TIMEOUT: &str = "snarkos_bft_leader_timeout_total";
    // Number of transmissions per proposed batch — reflects mempool fullness.
    // Example: p50 near 0 means empty mempool; p50 near MAX_TRANSMISSIONS means saturation.
    pub const PROPOSAL_BATCH_TRANSMISSIONS: &str = "snarkos_bft_proposal_batch_transmissions";
    // Certificates per committed subDAG — shows consensus commit depth.
    // Example: values > 10 indicate catch-up commits spanning multiple skipped leaders.
    pub const COMMIT_SUBDAG_CERTIFICATES: &str = "snarkos_bft_commit_subdag_certificates";
}

pub mod blocks {
    pub const TRANSACTIONS: &str = "snarkos_blocks_transactions_total";
    pub const SOLUTIONS: &str = "snarkos_blocks_solutions_total";
    pub const ACCEPTED_DEPLOY: &str = "snarkos_blocks_accepted_deploy";
    pub const ACCEPTED_EXECUTE: &str = "snarkos_blocks_accepted_execute";
    pub const REJECTED_DEPLOY: &str = "snarkos_blocks_rejected_deploy";
    pub const REJECTED_EXECUTE: &str = "snarkos_blocks_rejected_execute";
    pub const ABORTED_TRANSACTIONS: &str = "snarkos_blocks_aborted_transactions";
    pub const ABORTED_SOLUTIONS: &str = "snarkos_blocks_aborted_solutions";
    pub const PROOF_TARGET: &str = "snarkos_blocks_proof_target";
    pub const COINBASE_TARGET: &str = "snarkos_blocks_coinbase_target";
    pub const CUMULATIVE_PROOF_TARGET: &str = "snarkos_blocks_cumulative_proof_target";
}

pub mod consensus {
    // DEAD: Registered but never recorded anywhere in the codebase.
    pub const ADVANCE_TO_NEXT_BLOCK_LATENCY: &str = "snarkos_consensus_advance_to_next_block_latency_secs";
    // DEAD: Registered but never recorded anywhere in the codebase.
    pub const CHECK_NEXT_BLOCK_LATENCY: &str = "snarkos_consensus_check_next_block_latency_secs";
    // DEAD: Registered but never recorded anywhere in the codebase.
    pub const PREPARE_ADVANCE_TO_NEXT_QUORUM_BLOCK_LATENCY: &str =
        "snarkos_consensus_prepare_advance_to_next_quorum_block_latency_secs";
    pub const CERTIFICATE_COMMIT_LATENCY: &str = "snarkos_consensus_certificate_commit_latency_secs";
    pub const COMMITTED_CERTIFICATES: &str = "snarkos_consensus_committed_certificates_total";
    pub const BLOCK_LATENCY: &str = "snarkos_consensus_block_latency_secs";
    pub const BLOCK_LAG: &str = "snarkos_consensus_block_lag_ms";
    pub const UNCONFIRMED_TRANSACTIONS: &str = "snarkos_consensus_unconfirmed_transactions_total";
    pub const UNCONFIRMED_SOLUTIONS: &str = "snarkos_consensus_unconfirmed_solutions_total";
    pub const TRANSMISSION_LATENCY: &str = "snarkos_consensus_transmission_latency";
    pub const STALE_UNCONFIRMED_TRANSACTIONS: &str = "snarkos_consensus_stale_unconfirmed_transactions";
    pub const STALE_UNCONFIRMED_SOLUTIONS: &str = "snarkos_consensus_stale_unconfirmed_solutions";
    pub const VALIDATOR_PARTICIPATION: &str = "snarkos_consensus_validator_participation";
}

pub mod router {
    pub const CONNECTED: &str = "snarkos_router_connected_total";
    pub const CANDIDATE: &str = "snarkos_router_candidate_total";
    // DEAD: Registered but never set or updated anywhere in the codebase.
    pub const RESTRICTED: &str = "snarkos_router_restricted_total";
}

pub mod tcp {
    pub const TCP_TASKS: &str = "snarkos_tcp_tasks_total";
    // Monotonic byte counters for network bandwidth visibility via rate().
    // Example: rate(snarkos_tcp_bytes_sent_total[5m]) gives outbound bytes/sec for capacity planning.
    pub const BYTES_SENT: &str = "snarkos_tcp_bytes_sent_total";
    // Example: a drop in rate(snarkos_tcp_bytes_received_total[5m]) may explain leader timeouts.
    pub const BYTES_RECEIVED: &str = "snarkos_tcp_bytes_received_total";
    // TCP-level failures (queue full, send errors) — complements TCP_TASKS.
    // Example: a spike correlating with dropped bytes_sent rate indicates peer backpressure.
    pub const FAILURES: &str = "snarkos_tcp_failures_total";
}

pub mod build {
    pub const BUILD_INFO: &str = "snarkos_build_info";
}
