// keyboard.rs is the interface to the hardware keyboard, and 
// also holds the symbols for all the different keys.
// On ::new() it takes the pins on the micro that connect to the
// keyboard array. After that, it runs scan at the top of the main
// loop and returns the name of the key that is pressed.
// - There can only be one key pressed at a time
// - To shift, press the orange shift key. This is not passed to
// the main loop, but holds its status locally, so that the 
// keyboard returns the correct form of a key on the basis
// of whether a shift is applied;
//
// (It should be relatively easy to add a second shift key on this basis)


use defmt::Format;//{info, /*error, info, println, warn,*/ Format};
use defmt::info;//{warn, debug, error, info, trace}; //enables info! for debugging; 

use embassy_time::Timer;
use embassy_rp::{gpio::{Input, Output}};//, multicore::current_core};

use enumset::{enum_set, EnumSet, EnumSetType};

use crate::annunciators::Annunciators;

const SHIFT_KEY_POSITION: (usize, usize) = (1, 0);

// Setting the first to a number starts an auto-numbering system
#[derive(EnumSetType, Debug, Format)]
pub enum KeyName{
    Number0=0, 
    Number1,
    Number2,
    Number3,
    Number4,
    Number5,    //5
    Number6,
    Number7,
    Number8,
    Number9,
    Fn1,        //10
    Fn2, 
    Fn3, 
    Fn4, 
    Fn5,        
    Fn6,        //15
    SigmaPlus,
    Invert,
    Sqrt,
    Log,        
    Ln,         //20
    Xeq,
    Sto,
    Rcl,
    RollDown,   
    Sin,        //25
    Cos,
    Tan,
    Enter,
    XswapY,     
    PlusMinus,  //30
    E,
    Back,
    Up,
    Down,       
    Shift,     //35
    Exit,
    DecimalPoint,
    RunStop,
    Plus,       
    Minus,      //40
    Divide,
    Multiply,
    Error,
// Second functions follow:
    OnOff, TopFn,   Show,  Program,    Catalog,
    Assign,   Custom,       PgmFcn,   Print,
    SST,   Base,   Convert,  Flags,   Prob,
    BST,   Solver,   Integrate,   Matrix,   Stat,
    Alpha,  LastX,   Modes,   Disp,   Clear,
    Complex,   Percent,   Pi,   ASin,   ACos,   ATan,
    SigmaMinus,   YtoX,   XSquared,   TenToX,   EtoX,   GTO,
    Fn7,   Fn8,   Fn9,   Fn10,   Fn11,   Fn12  
}

pub const ENTER_AND_EDIT_ENTRY_MODE: EnumSet<KeyName> = enum_set!(
    KeyName::Number0 | KeyName::Number1 | KeyName::Number2 |    // These all work in stack mode
    KeyName::Number3 |  KeyName::Number4 |  KeyName::Number5 |  // and take you into number entry mode
    KeyName::Number6 |  KeyName::Number7 |  KeyName::Number8 |  
    KeyName::Number9 | KeyName::DecimalPoint | 
    KeyName::E );

pub const WORK_IN_ENTRY_MODE: EnumSet<KeyName> = enum_set!( 
    KeyName::PlusMinus | KeyName::Back | KeyName::Shift |
    KeyName::Number0 | KeyName::Number1 | KeyName::Number2 |    // These all work in stack mode
    KeyName::Number3 |  KeyName::Number4 |  KeyName::Number5 |  // when you're in number entry mode
    KeyName::Number6 |  KeyName::Number7 |  KeyName::Number8 |  
    KeyName::Number9 | KeyName::DecimalPoint | 
    KeyName::E );  // Works in number mode



static ROW_COL_MAP: [[KeyName; 6]; 8] = [
    [KeyName::Exit, KeyName::Number0, KeyName::DecimalPoint, KeyName::Error,  KeyName::RunStop, KeyName::Plus],
    [KeyName::Shift, KeyName::Number1, KeyName::Number2, KeyName::Error,  KeyName::Number3, KeyName::Minus],
    [KeyName::Down, KeyName::Number4, KeyName::Number5, KeyName::Error,  KeyName::Number6,KeyName::Multiply],
    [KeyName::Up, KeyName::Number7, KeyName::Number8, KeyName::Error, KeyName::Number9, KeyName::Divide],
    [KeyName::Enter, KeyName::Enter, KeyName::XswapY, KeyName::PlusMinus, KeyName::E, KeyName::Back],
    [KeyName::Sto, KeyName::Rcl, KeyName::RollDown, KeyName::Sin, KeyName::Cos, KeyName::Tan],
    [KeyName::SigmaPlus, KeyName::Invert, KeyName::Sqrt, KeyName::Log, KeyName::Ln, KeyName::Xeq],
    [KeyName::Fn1, KeyName::Fn2, KeyName::Fn3, KeyName::Fn4, KeyName::Fn5, KeyName::Fn6]
];

static SHIFTED_ROW_COL_MAP: [[KeyName; 6]; 8] = [
    [KeyName::OnOff, KeyName::TopFn, KeyName::Show, KeyName::Error, KeyName::Program,  KeyName::Catalog],
    [KeyName::Shift, KeyName::Assign, KeyName::Custom, KeyName::Error,  KeyName::PgmFcn, KeyName::Print],
    [KeyName::Down, KeyName::Base, KeyName::Convert, KeyName::Error,  KeyName::Flags, KeyName::Prob],
    [KeyName::Up, KeyName::Solver, KeyName::Integrate, KeyName::Error, KeyName::Matrix, KeyName::Stat],
    [KeyName::Alpha, KeyName::Alpha, KeyName::LastX, KeyName::Modes, KeyName::Disp, KeyName::Clear],
    [KeyName::Complex, KeyName::Percent, KeyName::Pi, KeyName::ASin, KeyName::ACos, KeyName::ATan],
    [KeyName::SigmaMinus, KeyName::YtoX, KeyName::XSquared, KeyName::TenToX, KeyName::EtoX, KeyName::GTO],
    [KeyName::Fn7, KeyName::Fn8, KeyName::Fn9, KeyName::Fn10, KeyName::Fn11, KeyName::Fn12]
];

pub const BINARY_OPERATOR_KEYS:  EnumSet<KeyName> = enum_set!(
    KeyName::Plus | KeyName::Minus | KeyName::Multiply | 
    KeyName::Divide | KeyName::YtoX | KeyName::Percent
);

pub const UNARY_OPERATOR_KEYS: EnumSet<KeyName> = enum_set!(
    KeyName::Enter |
    KeyName::Ln | KeyName::Invert | KeyName::Sqrt | KeyName::Log | //................. Keep going...
    KeyName::Sin | KeyName::Cos | KeyName::Tan |
    KeyName::ASin | KeyName::ACos | KeyName::ATan |
    KeyName::Pi | KeyName::PlusMinus | 
    KeyName::TenToX | KeyName::XSquared | KeyName::Back
);

pub const OTHER_OPERATOR_KEYS:  EnumSet<KeyName> = enum_set!(
    KeyName::RollDown | KeyName::XswapY //| KeyName::Shift is handled within the code
);
    
pub struct Keyboard{
    rows: [Input<'static>; 8],
    cols: [Output<'static>; 6],
    shifted: bool,
    shift_already_on: bool,
    // 

    previous_key_code: Option<(usize, usize, bool)>,
    current_key_code: Option<(usize, usize, bool)>,
    previous_key: Option<KeyName>,
    current_key: Option<KeyName>,
    raw_key_state: Option<(usize, usize, bool)>, //rows, cols, shift
    annunciators: Annunciators,
}

impl Keyboard {
    pub fn new( row_pins: [Input<'static>; 8], col_pins: [Output<'static>; 6]) -> Self {       
        Self {
            rows: row_pins,
            cols: col_pins,
            shifted: false,
            shift_already_on: false,
            previous_key_code: None,
            previous_key: None,
            current_key_code: None,
            current_key: None,
            raw_key_state: None,
            annunciators: Annunciators::new(),
        }
    }

    pub fn get_key(&mut self, ) -> Option<KeyName> {
        match self.raw_key_state  {
            Some((row, col, shifted)) => {
                self.previous_key_code = self.current_key_code;
                self.previous_key = self.current_key;
                self.current_key_code = Some((row, col, shifted));
                self.current_key = if shifted {
                    Some(SHIFTED_ROW_COL_MAP[row][col])
                } else {
                    Some(ROW_COL_MAP[row][col])
                };
            }
            None => {
                self.previous_key_code = self.current_key_code;
                self.previous_key = self.current_key;
                self.current_key_code = None;
                self.current_key = None;
            }
        }
        self.current_key
    }

 //******************************************************************************** */
    pub async fn scan(&mut self) ->  Option<KeyName> {//Option<u8> {

        let mut down_count = 0;
        let mut n_row = 0;
        let mut n_col = 0;
        
        // Scan the keyboard column at a time, looking to see which row button is
        // set high by a column. Count the number of times this happens to reject
        // multi-key pileups:
        for (nc, col) in self.cols.iter_mut().enumerate() {
            Timer:: after_millis(3).await;   

            col.set_high();
            for (nr, row) in self.rows.iter().enumerate()  {
                if row.is_high() {
                    down_count += 1; 
                    n_row = nr;
                    n_col = nc;
                }        
            }
            col.set_low();
        }
        if down_count != 1 {                // If none or more than one key are pressed, ignore
            self.current_key_code = None;
            self.current_key = None;
            return None;    
        }


// Here I have a key that can be processed. It has the row and column, and the shifted status. 

        if (n_row, n_col) == SHIFT_KEY_POSITION  {     // Shift key has been pressed     
            if self.previous_key_code.map(|(row, col, _)| (row, col)) != Some(SHIFT_KEY_POSITION){
                self.shifted = !self.shifted; 
                self.annunciators.set_shifted(self.shifted);
                if self.shifted {info!("kbd: after reversing: ----- shifted")} else {info!("kbd: after reversing:----- NOT shifted")};
                self.current_key_code = Some((n_row, n_col, self.shifted)); // shift key
                return None;
            } else {
                info!("kbd: Shift key already pressed - returning None");
                return None;
            }    
        }

        // self.current_key = if self.shifted {
        //     Some(SHIFTED_ROW_COL_MAP[n_row][n_col])
        // } else {
        //     Some(ROW_COL_MAP[n_row][n_col])
        // };


        info!("kbd: current key state is row: {}, col: {}, shifted: {}", n_row, n_col, self.shifted);



        // self.raw_key_state = Some((n_row, n_col, self.shifted));

        return None;
        // return self.get_key();
    }




//                 info!("Made it here");

//             self.raw_key_state = Some((n_row, n_col, self.shifted));
//             info!("kbd: current key state is row: {}, col: {}, shifted: {}", n_row, n_col, self.shifted);
//         }
// /        // self.raw_key_state = Some((n_row, n_col, self.shifted));

//         self.current_key = if self.shifted {
//             Some(SHIFTED_ROW_COL_MAP[n_row][n_col])
//         } else {
//             Some(ROW_COL_MAP[n_row][n_col])
//         };


//         info!("Current key is {}", self.current_key.unwrap());
        
        
//         // Doesn't continue until raw_key_state != current key state
//         // At this point, we have a unique key, a row and column.
//         // Only one key is pressed, so we can identify it uniquely
//         // if it is Shift (the orange key), then set shifted.

//         // Deal with shift key
//         if (n_row, n_col) == SHIFT_KEY_POSITION  {     // Shift key has been pressed     
//             if self.previous_key_code != Some(SHIFT_KEY_POSITION){
//                 self.shifted = !self.shifted; 
//                 self.annunciators.set_shifted(self.shifted);
//                 if self.shifted {info!("kbd: after reversing: ----- shifted")} else {info!("kbd: after reversing:----- NOT shifted")};
//                 self.current_key_code = Some(SHIFT_KEY_POSITION); // shift key
//                 return None;
//             } else {
//                 info!("kbd: Shift key already pressed - returning None");
//                 return None;
//             }    
//         }
//         // Then pick the keyboard mapping depending on
//         // whether shift is active or not
//         let key = if self.shifted {
//             info!("kbd: Fetching SHIFTED key__________________");
//             self.shifted=false;
//             self.shift_already_on = true;
//             self.annunciators.set_shifted(false);
//             self.current_key_code = None;
//             // rc = (Some(n_row), Some(n_col));
//             Some(SHIFTED_ROW_COL_MAP[n_row][n_col])
//         } else {
//             if self.shift_already_on {
//                 info!("kbd: Shift already on - returning None");
//                 None
//             } else {
//                 info!("kbd: Fetching UNSHIFTED key________________");        
//                 Some( ROW_COL_MAP[n_row][n_col])
//             }
//         };
    
//         if self.current_key == key {
//             info!("kbd: self.current_key is {}", key);
//             return None;        // Need to unpress key before pressing again to get two keys
//         }
//         self.current_key = key;
//         key
}     




#[unsafe(link_section = ".bi_entries")]
#[used]
pub static PICOTOOL_ENTRIES: [embassy_rp::binary_info::EntryAddr; 4] = [
    embassy_rp::binary_info::rp_program_name!(c"rust_button_first"),
    embassy_rp::binary_info::rp_program_description!(
        c"RPN calculator based on HP42"
    ),
    embassy_rp::binary_info::rp_cargo_version!(),
    embassy_rp::binary_info::rp_program_build_attribute!(),
];

// End of file