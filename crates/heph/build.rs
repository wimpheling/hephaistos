fn main() {
    connectrpc_build::Config::new()
        .files(&["../../proto/hephaistos/v1/layer1.proto"])
        .includes(&["../../proto"])
        .include_file("_connectrpc.rs")
        .compile()
        .expect("generate ConnectRPC bindings");
}
