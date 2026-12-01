// The iOS program: it only starts the game, which is the client library
// (`crates/client/src/lib.rs`), linked in as a static library. Bevy's window
// (winit) then runs the app on this, the main thread, and never returns.

extern void main_rs(void);

int main(int argc, char *argv[]) {
    (void)argc;
    (void)argv;
    main_rs();
    return 0;
}
