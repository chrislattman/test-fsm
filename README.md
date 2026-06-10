# Traffic Light Finite State Machines in C and Rust

The Rust example uses the Typesafe pattern which is not available in C, and demonstrates several safety features:

- `TrafficLight<Green>` only exists if transitioned from `TrafficLight<Red>`
- Calling anything other than `yellow()` from `TrafficLight<Green>` is a compile error
- Transition methods take ownership of `self` (note they do not have `&self` as arguments) which prevents further use of the consumed variable at compile time

C++ offers the first 2 safety guarantees but not the third.
