use defmt::Format;//{info, /*error, info, println, warn,*/ Format};
use defmt::info;

use embassy_time::Timer;
use embassy_rp::{gpio::{Input, Output}};//, multicore::current_core};

use enumset::{enum_set, EnumSet, EnumSetType};

use crate::display::Annunciators;

// use crate::keyboard;
// use crate::display;
// use crate::keyboard::KeyName::{Orange, PlusMinus, XswapY};
// use crate::enum_dispatch;   - used for dynamic dispatch of enums, but not needed here YET

// use std::ops::{Index, IndexMut};

// #[derive(Debug, Format, Clone, Copy, PartialEq, Eq)]
// #[repr(u8)]
// pub enum KeyName{//     Fn1=1, Fn2, Fn3, Fn4, Fn5, Fn6,//     SigmaPlus,//     Invert,//     Sqrt,
//     Log,//     Ln,//     Xeq,//     Sto,//     Rcl,//     RollDown,//     Sin,
//     Cos,//     Tan,//     Enter,//     XswapY,//     PlusMinus,//     E,//     Back,
//     Up,//     Down,//     Orange,//     OnOff,//     DecimalPoint,//     RunStop,
//     Plus,//     Minus,//     Divide,//     Multiply,//     Number(u8),//     Error,// }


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
    Orange,     //35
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
    KeyName::PlusMinus | KeyName::Back | KeyName::Orange |
    KeyName::Number0 | KeyName::Number1 | KeyName::Number2 |    // These all work in stack mode
    KeyName::Number3 |  KeyName::Number4 |  KeyName::Number5 |  // when you're in number entry mode
    KeyName::Number6 |  KeyName::Number7 |  KeyName::Number8 |  
    KeyName::Number9 | KeyName::DecimalPoint | 
    KeyName::E );// Works in number mode



static ROW_COL_MAP: [[KeyName; 6]; 8] = [
    [KeyName::Exit, KeyName::Number0, KeyName::DecimalPoint, KeyName::Error,  KeyName::RunStop, KeyName::Plus],
    [KeyName::Orange, KeyName::Number1, KeyName::Number2, KeyName::Error,  KeyName::Number3, KeyName::Minus],
    [KeyName::Down, KeyName::Number4, KeyName::Number5, KeyName::Error,  KeyName::Number6,KeyName::Multiply],
    [KeyName::Up, KeyName::Number7, KeyName::Number8, KeyName::Error, KeyName::Number9, KeyName::Divide],
    [KeyName::Enter, KeyName::Enter, KeyName::XswapY, KeyName::PlusMinus, KeyName::E, KeyName::Back],
    [KeyName::Sto, KeyName::Rcl, KeyName::RollDown, KeyName::Sin, KeyName::Cos, KeyName::Tan],
    [KeyName::SigmaPlus, KeyName::Invert, KeyName::Sqrt, KeyName::Log, KeyName::Ln, KeyName::Xeq],
    [KeyName::Fn1, KeyName::Fn2, KeyName::Fn3, KeyName::Fn4, KeyName::Fn5, KeyName::Fn6]
];

static SHIFTED_ROW_COL_MAP: [[KeyName; 6]; 8] = [
    [KeyName::OnOff, KeyName::TopFn, KeyName::Show, KeyName::Error, KeyName::Program,  KeyName::Catalog],
    [KeyName::Orange, KeyName::Assign, KeyName::Custom, KeyName::Error,  KeyName::PgmFcn, KeyName::Print],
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
    KeyName::Ln | KeyName::Invert | KeyName::Sqrt | KeyName::Log | //................. Keep going...
    KeyName::Sin | KeyName::Cos | KeyName::Tan |
    KeyName::ASin | KeyName::ACos | KeyName::ATan |
    KeyName::Pi | KeyName::PlusMinus | 
    KeyName::TenToX | KeyName::XSquared | KeyName::Back
);

pub const OTHER_OPERATOR_KEYS:  EnumSet<KeyName> = enum_set!(
    KeyName::RollDown | KeyName::XswapY //| KeyName::Orange 
);

pub struct Keyboard{
    rows: [Input<'static>; 8],
    cols: [Output<'static>; 6],
    shifted: bool,
    // 
    current_key: Option<(usize, usize)>,
    // raw_key_state: Option<(usize, usize)>,
    annunciators: Annunciators,
}

impl Keyboard {
    pub fn new( row_pins: [Input<'static>; 8], col_pins: [Output<'static>; 6], ) -> Self {       
        Self {
            rows: row_pins,
            cols: col_pins,
            shifted: false,
            current_key: None,
            // raw_key_state: None,
            annunciators: Annunciators::new(),
        }
    }
    
    // pub fn is_shifted(&self)->bool{
    //     self.shifted
    // }
/*
I want one keypress to come through the scanning process
If there is more than one, then bail
If there is one, is it the same one as last time? If it is, ignore it.
If not: 
    check if the keypress is same as previous
    if so, return
        if not - we have a single new keypress

Is the keypress a shift key? 
    Change the shift state
If not, 
    is shift active or not? -> return key from keypress via key maps for shifted and not.












*/



 //******************************************************************************** */
    pub async fn scan(&mut self) -> Option<KeyName> {
        let mut down_count = 0;
        let mut n_row = 0;
        let mut n_col = 0;

        // Scan each column and reject multi-key presses.
        for (nc, col) in self.cols.iter_mut().enumerate() {
            Timer::after_millis(3).await;

            col.set_high();
            for (nr, row) in self.rows.iter().enumerate() {
                if row.is_high() {
                    down_count += 1;
                    n_row = nr;
                    n_col = nc;
                }
            }
            col.set_low();
        }

        if down_count != 1 {
            self.current_key = None;
            return None;
        }

        if self.current_key == Some((n_row, n_col)) {
            return None;
        }
        self.current_key = Some((n_row, n_col));

        if (n_row, n_col) == (1, 0) {
            self.shifted = !self.shifted;
            self.annunciators.set_shift(self.shifted);
            info!("Shift key pressed");
            return None;
        }

        let key = if self.shifted {
            self.shifted = false;
            self.annunciators.set_shift(false);
            SHIFTED_ROW_COL_MAP[n_row][n_col]
        } else {
            ROW_COL_MAP[n_row][n_col]
        };

        Some(key)
    }




    // // Keep going - this is smelling okay..


//         }





// info!(">>>>>>>>>>>>>>>>> Downcount=1, row: {}, col: {}", n_row, n_col);

//         // At this point, we have a unique key, a row and column.
//         // Only one key is pressed, so we can identify it uniquely
//         // if it is Orange, then set shifted. This should only 
//         // happen once, because once shifted is set, it is set
//         // for a while.
//         let mut key: Option<KeyName> = None;
//         if (n_row, n_col) == (1,0) {                        // Orange key has been pressed
//             if self.current_key != Some(KeyName::Orange) {  // as a new key: (1,0), so if the current
//                                                             // key is not orange

//                 self.shifted = !self.shifted;               // change the state of shifted
//                 self.annunciators.set_shift(self.shifted);  
// info!("Shifted changed to {}", self.shifted);
//                 self.current_key = Some(KeyName::Orange);   // Set the current key to Orange
//             };
//         } else {                                            // The key pressed is NOT Orange
//             // Pick the keyboard mapping depending on
//             // whether it is shifted or not
//             key = if self.shifted {
// info!("Fetching SHIFTED key__________________");
//                 self.shifted=false;
//                 Some(SHIFTED_ROW_COL_MAP[n_row][n_col])
//             } else {
// info!("Fetching UNSHIFTED key________________");        
//                 Some( ROW_COL_MAP[n_row][n_col])
//             };
// info!("Key is {}", &key);
//         };

//         if  key == Some(KeyName::Orange){
//             info!("Returning None: key = Orange");
//             return None;        // Need to unpress key before pressing again to get two keys
//         } else {
//             if self.current_key == key {
//                 info!("Returning None - duplicate key");
//                 return None;        // Need to unpress key before pressing again to get two keys
//             }
//             self.current_key = key;
//             let k = if key == Some(KeyName::Orange) {/*info!("none");*/ None} else {key};   // Don't return the shift key
//             info!("from keyboard scan: {}", k);
//             k
//         }
//     }     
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