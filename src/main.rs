#![no_main]
// extern crate alloc;

#![no_std]
mod annunciators;
mod calculate;
use calculate::Calculate;

use core::{cell::RefCell};
use cortex_m::asm::delay;
use crate::{display::Annunciators, keyboard::{ OTHER_OPERATOR_KEYS, UNARY_OPERATOR_KEYS}, stack::Stack}; //KeyName::Number0,

use {defmt_rtt as _, panic_probe as _};

use defmt::{warn, debug, error, info, trace}; //enables info! for debugging; 

mod display;
use display::DisplayStruct;
use display::DisplayStyle;
use display_interface_spi::SPIInterface;

use embassy_embedded_hal::shared_bus::blocking::spi::SpiDeviceWithConfig;
use embassy_executor::Spawner;

use embassy_rp::gpio::{Level, Output};
use embassy_rp::gpio::{Input, Pull};
use embassy_rp::peripherals::{SPI0};
use embassy_rp::spi;
use embassy_rp::spi::{Blocking, Spi};//, ClkPin, Config, MisoPin, MosiPin};


use embedded_graphics::mono_font::ascii::{FONT_6X10, FONT_7X13, FONT_9X18};//, ,FONT_10X20 FONT_9X18_BOLD};
// use profont::PROFONT_14_POINT;
use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::pixelcolor::BinaryColor;

use embassy_sync::blocking_mutex::Mutex;
use embassy_sync::blocking_mutex::raw::NoopRawMutex;

// use heapless::String;
mod flash_led;
use flash_led::FlashLed;

mod keyboard;
use keyboard::{Keyboard, KeyName, ENTER_AND_EDIT_ENTRY_MODE, WORK_IN_ENTRY_MODE, BINARY_OPERATOR_KEYS};

mod eng_fmt;

mod line_edit;
use line_edit::LineEdit;

use line_edit::{EDIT_LENGTH};

use st7565::GraphicsPageBuffer;
use st7565::displays::DOGL128_6;
use st7565::ST7565;
use st7565::modes::GraphicsMode;

use defmt::*;

// use embassy_rp::{Peri, PeripheralType};
// use embassy_time::Delay;
// use embassy_time::{Duration, Timer};


// use embedded_graphics::primitives::{Circle, PrimitiveStyle, Rectangle};
// use embedded_graphics::mono_font::ascii::{ FONT_10X20,  FONT_9X18_BOLD};
// use embedded_graphics::mono_font::MonoTextStyle;
// use embedded_graphics::pixelcolor::BinaryColor;
// use embedded_graphics::{prelude::*};
// use embedded_graphics::text::Text;

// use embedded_hal::spi::SpiDevice;
// use embedded_hal::digital::{InputPin, OutputPin};


// use embassy_executor::Spawner;
// use embassy_rp::gpio;

use heapless::{format, String};

mod stack;


use {defmt_rtt as _, panic_probe as _};

// Program metadata for `picotool info`.
// This isn't needed, but it's recomended to have these minimal entries.
#[unsafe(link_section = ".bi_entries")]
#[used]
pub static PICOTOOL_ENTRIES: [embassy_rp::binary_info::EntryAddr; 4] = [
    embassy_rp::binary_info::rp_program_name!(c"Calculator"),
    embassy_rp::binary_info::rp_program_description!(
        c"A Reverse Polish Notation (RPN) calculator based on the HP42 or the HP32SII"
    ),
    embassy_rp::binary_info::rp_cargo_version!(),
    embassy_rp::binary_info::rp_program_build_attribute!(),
];

#[derive(Clone, Copy, Debug, Format, PartialEq)]
pub enum State {
    Entry,
    Calculating,
}

#[defmt::panic_handler]
fn panic() -> ! {
    cortex_m::asm::udf()
}

#[embassy_executor::main]
async fn main (_spawner: Spawner) {
    let p = embassy_rp::init(Default::default());

    // Give a quick flash on the RP2350 LED to show that the device is alive.
    let pico_led = &mut Output::new(p.PIN_25, Level::High);
    {
        let flash_led = &mut FlashLed::new(pico_led, 20_000_000);
        flash_led.flash();
    }


    let mut state: State;//=State::Entry;

    let a0 = Output::new(p.PIN_27, Level::Low);   
    let display_config = spi::Config::default();

    let spi = Spi::new_blocking(p.SPI0, p.PIN_18, p.PIN_19, p.PIN_20, display_config.clone());
    let spi_bus: Mutex<NoopRawMutex, _> = Mutex::new(RefCell::new(spi));
    let display_spi=SpiDeviceWithConfig::new(&spi_bus, Output::new(p.PIN_21, Level::High), display_config);
    let display_interface: SPIInterface<SpiDeviceWithConfig<'_, NoopRawMutex, Spi<'_, SPI0, Blocking>, Output<'_>>, Output<'_>> = SPIInterface::new(display_spi, a0);
    
    let mut page_buffer = GraphicsPageBuffer::new();
    
    // let mut stack = stack::Stack::new(0.0, 0.0, 0.1,0.0, false, 3);

    let display: ST7565<SPIInterface<embassy_embedded_hal::shared_bus::blocking::spi::SpiDeviceWithConfig<'_, NoopRawMutex, embassy_rp::spi::Spi<'_, 
                SPI0, embassy_rp::spi::Blocking>, Output<'_>>, Output<'_>>, DOGL128_6, GraphicsMode<'_, 128, 8>, 128, 64, 8> 
                = st7565::ST7565::new(display_interface, DOGL128_6)
        .into_graphics_mode(&mut page_buffer);       
    let reset_pin = Output::new(p.PIN_28, Level::Low);
    let font = MonoTextStyle::new(&FONT_9X18, BinaryColor::On);
    
    let stacknames_font = MonoTextStyle::new(&FONT_7X13, BinaryColor::On);
    let e_font = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
    let number_style = DisplayStyle::E(3);
    let annunciators = Annunciators::new();
    annunciators.set_shift(true);
  
    let mut display = DisplayStruct::new(
        display, //: ST7565<SPIInterface<embassy_embedded_hal::shared_bus::blocking::spi::SpiDeviceWithConfig<'a, NoopRawMutex, embassy_rp::spi::Spi<'a, SPI0, embassy_rp::spi::Blocking>, Output<'a>>, Output<'a>>, DOGL128_6, GraphicsMode<'a, 128, 8>, 128, 64, 8>,
        reset_pin,  
        font,// MonoTextStyle<'a, BinaryColor>,
        stacknames_font, //: MonoTextStyle<'a, BinaryColor>,
        e_font, //: MonoTextStyle<'a, BinaryColor>,
        number_style,
        annunciators,
        // &mut stack_view
    );
    // display.display.reset(@mut )

    display.set_on(true);
    let _ = display.screen.flush();
    display.set_on(true);
    display.set_shift(true);

    //     let num_str: String<20> =  format!("{}", num).unwrap();//Format!("{}".num);
    //     let _ =Text::new(&num_str, Point::new(0, 13), font)
    //             .draw(&mut display);



    display.update_stack_display(None);
    //     loop{
        
    // }

    let mut keyboard = Keyboard::new(
        [
            Input::new(p.PIN_2, Pull::Down),
            Input::new(p.PIN_3, Pull::Down),
            Input::new(p.PIN_4, Pull::Down),
            Input::new(p.PIN_5, Pull::Down),
            Input::new(p.PIN_6, Pull::Down),
            Input::new(p.PIN_7, Pull::Down),
            Input::new(p.PIN_8, Pull::Down),
            Input::new(p.PIN_9, Pull::Down),
        ],
        [
            Output::new(p.PIN_10, Level::Low),
            Output::new(p.PIN_11, Level::Low),
            Output::new(p.PIN_12, Level::Low),
            Output::new(p.PIN_13, Level::Low),
            Output::new(p.PIN_14, Level::Low),
            Output::new(p.PIN_15, Level::Low),
        ],
    );

    // let mut _machine_state: State = State::Entry;
    // info!("before calculate");
    let mut calculate : Calculate = Calculate::new(); 
    // info!("after calculate");

    display.set_number_style(DisplayStyle::E(3));
    // info!("after calculate and set number style");

    display.update_stack_display(None);     // Put out initial stack display - all zeros, no entry line
    let mut line_edit = LineEdit::new();
    // let mut previous_state: State = machine_state;

    // let mut skip_key = false;  // Can't remember why I wanted to do this?
    // let mut editing : bool = false;
    // info!("before main loop");

    // flash_led::FlashLed::new()
    

// This diagnostic will show the current logging level:

    trace!("Trace is on");        
    debug!("Debug is on");
    info!("Info is on");
    warn!("Warn is on");
    error!("Error is on\n");


    // let mut entry_mode = false;
    pico_led.set_level(Level::Low);
    delay(30_000_000);
    pico_led.set_level(Level::High);
    delay(30_000_000);
    pico_led.set_level(Level::Low);

    let _ = display.screen.flush();

    // ******************************************************************************************** //
    state = State::Calculating;
    // let mut orange_shift_active = false;    // Orange shift key is active

    
    loop{
        delay(1_000_000); //100E6 is about once per second

        // info!("starting loop"); // Loop is working
        let key = match keyboard.scan().await {
            Some(k) => k,
            None => { 
                // info!("Returns none"); 
                continue;
            },
        }; 
        
        // info!("__________Mode in: {}", state);
        // info!("Main: key pressed---------------> {}", key);
        
        if key == KeyName::OnOff {
            display.set_on(!display.is_on());
            continue;
        }

        if state != State::Entry {             
            if ENTER_AND_EDIT_ENTRY_MODE.contains(key) {
                state = State::Entry;
                Stack::push_x();
                display.update_stack_display(None);

                pico_led.set_level(Level::High);
                line_edit.clear();

                debug!(">>>>  We're going to start number entry with {}",key);
            }
        }

        // Next: hitting anything stops entry, but now I need to take action
        // according to what is pressed. For example, Enter would push X,
        // duplicating it into Y 

        if state == State::Entry {
            if WORK_IN_ENTRY_MODE.contains(key) {
                match line_edit.process_number_keys(key){
                    Some(s) =>{
                         display.update_stack_display(Some(s));
                    }
                    None=>{
                        // There is nothing in line_edit
                        let mut output: String<EDIT_LENGTH>=format!("").unwrap();
                        let _ = output.push('0');
                        let _ = output.push('.');
                        let _ = output.push('0');

                        state = State::Calculating;
                        let ds: DisplayStyle = DisplayStyle::E(3);
                        display.update_stack_display(Some(output));
                    }
                }
                // info!("display updated");
            } else {
                // info!("Leaving entry mode");
                state = State::Calculating;
                pico_led.set_level(Level::Low);
                let line = line_edit.value();

                if line.is_some(){
                    Stack::set_x(line.unwrap());                    // Unwrap onto stack
                    stack::set_lastx(line.unwrap());            // Unwrap into last_x as well
                    // Stack::push();
                    display.update_stack_display(None);
                }
            }
        }

        if state == State::Calculating{    
            if BINARY_OPERATOR_KEYS.contains(key){
                calculate.process_binary_operator(key);
            } else if UNARY_OPERATOR_KEYS.contains(key){
                calculate.process_unary_operator(key);
            } else if OTHER_OPERATOR_KEYS.contains(key){
                calculate.process_other_key(key)
            } else if key == KeyName::Enter{
                info!("Enter in state==Calculating");
                // let s = Stack::get_all();
                // info!("stack: x = {}, y = {}, z = {}, t = {}", s.0, s.1, s.2, s.3 );
                Stack::push_x();
                display.update_stack_display(None);
            } else if key == KeyName::Orange{
                info!("key is Orange: about to call usd in main --------- MIGHT BE ISSUE HERE");
                // display.set_shift(orange_shift_active);
                display.update_stack_display(None);
            } else {
                warn!("Key: {} is not implemented yet", key)
            }
            display.update_stack_display(None);
        }

        // info!("__________Mode out: {}", state);
    }
        
}
        
