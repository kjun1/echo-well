# Start one loopback game server. The operating system selects a free port.
start_runtime() {
    local addr
    addr=$(mktemp)
    "$@" >"$addr" &
    runtime_pid=$!
    ready_file=$addr
    trap 'kill "$runtime_pid" 2>/dev/null || true; wait "$runtime_pid" 2>/dev/null || true; rm -f -- "$ready_file"' EXIT
    trap 'exit 130' INT
    trap 'exit 143' TERM
    for ((i=0; i<160; i++)); do
        [[ -s "$addr" ]] && break
        kill -0 "$runtime_pid" 2>/dev/null || return 1
        sleep .04
    done
    read -r PLEATWAKE_URL <"$addr" || { echo 'Battle runtime failed to start.' >&2; return 1; }
    export PLEATWAKE_URL
}
