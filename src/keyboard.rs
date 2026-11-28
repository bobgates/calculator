use defmt::Format;//{info, /*error, info, println, warn,*/ Format};
// use defmt::info;

use embassy_time::Timer;
use embassy_rp::{gpio::{Input, Output}};//, multicore::current_core};

use enumset::{enum_set, EnumSet, EnumSetType};

use crate::keyboard::KeyName::{PlusMinus, XswapY};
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
    OnOff,
    DecimalPoint,
    RunStop,
    Plus,       
    Minus,      //40
    Divide,
    Multiply,
    Error,
}

pub const ENTER_AND_EDIT_ENTRY_MODE: EnumSet<KeyName> = enum_set!(
    KeyName::Number0 | KeyName::Number1 | KeyName::Number2 |    // These all work in stack mode
    KeyName::Number3 |  KeyName::Number4 |  KeyName::Number5 |  // and take you into number entry mode
    KeyName::Number6 |  KeyName::Number7 |  KeyName::Number8 |  
    KeyName::Number9 | KeyName::DecimalPoint | 
    KeyName::E );

pub const WORK_IN_ENTRY_MODE: EnumSet<KeyName> = enum_set!( 
    KeyName::PlusMinus | KeyName::Back |
    KeyName::Number0 | KeyName::Number1 | KeyName::Number2 |    // These all work in stack mode
    KeyName::Number3 |  KeyName::Number4 |  KeyName::Number5 |  // when you're in number entry mode
    KeyName::Number6 |  KeyName::Number7 |  KeyName::Number8 |  
    KeyName::Number9 | KeyName::DecimalPoint | 
    KeyName::E );// Works in number mode



static ROW_COL_MAP: [[KeyName; 6]; 8] = [
    [KeyName::OnOff, KeyName::Number0, KeyName::DecimalPoint, KeyName::Error,  KeyName::RunStop, KeyName::Plus],
    [KeyName::Orange, KeyName::Number1, KeyName::Number2, KeyName::Error,  KeyName::Number3, KeyName::Minus],
    [KeyName::Down, KeyName::Number4, KeyName::Number5, KeyName::Error,  KeyName::Number6,KeyName::Multiply],
    [KeyName::Up, KeyName::Number7, KeyName::Number8, KeyName::Error, KeyName::Number9, KeyName::Divide],
    [KeyName::Enter, KeyName::Enter, KeyName::XswapY, KeyName::PlusMinus, KeyName::E, KeyName::Back],
    [KeyName::Sto, KeyName::Rcl, KeyName::RollDown, KeyName::Sin, KeyName::Cos, KeyName::Tan],
    [KeyName::SigmaPlus, KeyName::Invert, KeyName::Sqrt, KeyName::Log, KeyName::Ln, KeyName::Xeq],
    [KeyName::Fn1, KeyName::Fn2, KeyName::Fn3, KeyName::Fn4, KeyName::Fn5, KeyName::Fn6]
];

pub const BINARY_OPERATOR_KEYS:  EnumSet<KeyName> = enum_set!(
    KeyName::Plus | KeyName::Minus | KeyName::Multiply | 
    KeyName::Divide 
);

pub const UNARY_OPERATOR_KEYS: EnumSet<KeyName> = enum_set!(
    KeyName::Ln | KeyName::Invert | KeyName::Sqrt | KeyName::Log | //................. Keep going...
    KeyName::Sin | KeyName::Cos | KeyName::Tan | PlusMinus 
);

pub const OTHER_OPERATOR_KEYS:  EnumSet<KeyName> = enum_set!(
    KeyName::RollDown | XswapY
);

pub struct Keyboard{
    rows: [Input<'static>; 8],
    cols: [Output<'static>; 6],
    current_key: Option<KeyName>,
}

impl Keyboard {
    pub fn new( row_pins: [Input<'static>; 8], col_pins: [Output<'static>; 6], ) -> Self {
        
        
        
        Self {
            rows: row_pins,
            cols: col_pins,
            current_key: None,
        }
    }
    
    // Scans the hardware and returns a key, mapped as defined above
    // if one has been pressed, else None
    pub async fn scan(&mut self) ->  Option<KeyName> {//Option<u8> {
// info!("In kbd scan");

        let mut down_count = 0;
        let mut n_row = 0;
        let mut n_col = 0;
        
        for (nc, col) in self.cols.iter_mut().enumerate() {
            Timer:: after_millis(3).await;   

            col.set_high();
// info!("Col {} set high", nc);
            for (nr, row) in self.rows.iter().enumerate()  {
                    if row.is_high() {
                    down_count += 1;
                    // n_true_rows += 1;
                    // info!("{} rows true", n_true_rows); 
                    n_row = nr;
                    n_col = nc;
                }        
            }
            col.set_low();
// info!("Col {} set low", nc);

        }
        if down_count == 0 {
            self.current_key = None;
            return None;    
        }

        if down_count == 1 {                            // Only one key is pressed, so we can identify it
//info!("Key {:?} pressed", ROW_COL_MAP[n_row][n_col]);
            let key = Some( ROW_COL_MAP[n_row][n_col]);
            if self.current_key == key {
                    return None;        // Need to unpress key before pressing again to get two keys
            } else {
                self.current_key = key;
                return match key{
                    None => None,
                    Some(key)=> Some(key)
                }
            }
        }
        None
    }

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
