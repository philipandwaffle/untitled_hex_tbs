pub mod turn_sm;

// struct StateMachine {
//     cur_state: usize,
//     states: Vec<Box<dyn State + Sync + Send>>,
//     inputs: Vec<Box<dyn Input + Sync + Send>>,
//     transitions: HashMap<usize, Vec<[usize; 2]>>,
//     started: bool,
// }
// impl StateMachine {
//     pub fn new(
//         states: Vec<Box<dyn State + Sync + Send>>,
//         inputs: Vec<Box<dyn Input + Sync + Send>>,
//         transitions: HashMap<usize, Vec<[usize; 2]>>,
//     ) -> Self {
//         return Self {
//             cur_state: 0,
//             states,
//             inputs,
//             transitions,
//             started: false,
//         };
//     }

//     pub fn advance(&mut self) {
//         if !self.started {
//             self.states[self.cur_state].enter();
//         }

//         if self.transitions.contains_key(&self.cur_state) {
//             return;
//         }

//         let mut state_changed = false;
//         for [input_index, new_state] in self.transitions[&self.cur_state].clone() {
//             if self.inputs[input_index].is_activated() {
//                 self.states[self.cur_state].exit();
//                 self.cur_state = new_state;
//                 self.states[self.cur_state].enter();
//                 state_changed = true;
//                 break;
//             }
//         }

//         if !state_changed {
//             self.states[self.cur_state].process();
//         }
//     }
// }

// trait State<A, B, C> {
//     fn enter(&self, args: A);
//     fn process(&self, args: B);
//     fn exit(&self, args: C);
// }
// trait Input {
//     fn is_activated(&self) -> bool;
// }
