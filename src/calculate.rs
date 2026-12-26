// #![no_std]
use core::f64::consts::PI;
use core::panic;
use defmt::info;//{warn, debug, error, info, trace}; //enables info! for debugging; 


use crate::keyboard::{KeyName, OTHER_OPERATOR_KEYS};
use crate::keyboard::{BINARY_OPERATOR_KEYS, UNARY_OPERATOR_KEYS};
// use crate::keyboard::
use libm::{/*ceil, */ acos, cos, exp, /*fabs, floor, fmod,*/ log, log10, pow, /*round,*/ asin, sin, sqrt, atan, tan};
use crate::stack::Stack;
// use crate::stack::STACK;

pub struct Calculate {//<'a>
    // orange: bool
    // temp_stack = 

    // stack: &'a mut [f64;4],
}



impl <'a>Calculate{

    pub fn new()->Self{
        Self{
            // orange: false,    
        }
    }

    // pub fn rolldown(&mut self){
    //    let mut stack  = Stack::get_all();
    //     let x = stack.0;
    //     stack.0 = stack.1;
    //     stack.1 = stack.2;
    //     stack.2 = stack.3;
    //     stack.3 = x;
    //     Stack::set_all(stack.0, stack.1, stack.2, stack.3, stack.4, stack.5);  
    // }
    // pub fn pop(&mut self)->f64{
    //    let mut stack  = Stack::get_all();
    //     let x = stack.0;
    //     stack.0 = stack.1;
    //     stack.1 = stack.2;
    //     stack.2 = stack.3;
    //     Stack::set_all(stack.0, stack.1, stack.2, stack.3, stack.4, stack.5);  
    //     x
    // }
    // pub fn swap_xy(&mut self){
    //     let mut stack  = Stack::get_all();
    //     let x = stack.0;
    //     stack.0 = stack.1;
    //     stack.1 = x;
    //     Stack::set_all(stack.0, stack.1, stack.2, stack.3, stack.4, stack.5);   
    // }


    // // If value is Some(), push it onto the stack.
    // // otherwise, just push the stack, duplicating x into y
    // pub fn push(&mut self, value: Option<f64>){
    //     // Take a value and push it onto the stack

    //     let mut stack  = Stack::get_all();
    //     stack.3 = stack.2;
    //     stack.2 = stack.1;
    //     stack.1 = stack.0;
    //     if value.is_some(){
    //         stack.0 = value.unwrap();
    //     }
    //     Stack::set_all(stack.0, stack.1, stack.2, stack.3, stack.4, stack.5);  
    // }

    // // call this when number entering ends with the application of a function:
    // // It puts entered number in x, all else stays the same.

    // pub fn enter(&mut self, value: Option<f64>){
    //     let mut stack = Stack::get_all();
    //      if value.is_some(){
    //         stack.0 = value.unwrap();
    //         Stack::set_all(stack.0, stack.1, stack.2, stack.3, stack.4, stack.5);
    //      }
    // }

    pub fn process_binary_operator(&mut self, key: KeyName){      // puts result on s tack
        // info!("process_calculate_key: {}", key);    

        let mut stack  = Stack::get_all();
        info!("calculate: ! x = {}, y = {}, z = {}, t = {}", stack.0, stack.1, stack.2, stack.3);

        if BINARY_OPERATOR_KEYS.contains(key){
            let x = stack.0;
            let y = stack.1;
            info!("x = {}, y= {}", x, y);
            let result = match key {
                KeyName::Plus => y + x,
                KeyName::Minus => y - x,
                KeyName::Multiply => y * x,
                KeyName::Divide => y / x,
                KeyName::YtoX => pow(y,x),
                KeyName::Percent => y/100.0*x,
                _ => panic!("process_calculate_key: unknown operator key: {:?}", key),
            }; 
            // info!("BINARY_OPERATOR_KEYS Result = {}", result);
            stack.0 = result;
            stack.1 = stack.2;
            stack.2 = stack.3;  
            // info!("> x = {}, y = {}, z = {}, t = {}", stack.0, stack.1, stack.2, stack.3);

            Stack::set_all(stack.0, stack.1, stack.2, stack.3, stack.4, stack.5);
            return;
        } 
        
    }
    pub fn process_unary_operator(&mut self, key: KeyName){
        info!("calculate: Process unary operator: {}", key);
        if UNARY_OPERATOR_KEYS.contains(key) {
            let x = Stack::get_x();
            // info!("**** degrees x = {}", x);
            // info!("**** radians x = {}", x.to_radians());

            if key == KeyName::Enter{
                Stack::push();
                return;
            }

            let result = match key{
                KeyName::Back => 0.0,
                KeyName::Cos => cos(x.to_radians()),
                KeyName::ACos => acos(x).to_degrees(),
                KeyName::EtoX => exp(x),
                KeyName::Invert =>  1.0/x,
                KeyName::Ln => log(x),
                KeyName::Log => log10(x),
                KeyName::Pi => PI,
                KeyName::PlusMinus => -x,
                KeyName::Sin => sin(x.to_radians()),
                KeyName::ASin => asin(x).to_degrees(),
                KeyName::Sqrt => sqrt(x),
                KeyName::Tan => tan(x.to_radians()),    
                KeyName::ATan => atan(x).to_degrees(),    
                KeyName::TenToX => pow(10.0,x),     
                KeyName::XSquared  => pow(x, 2.0f64),
                _ => panic!("process_calculate_key: unknown operator key: {:?}", key),
            };
            Stack::set_x(result);


        };     
    }

    pub fn process_other_key(&mut self, key: KeyName){
        info!("calculate: Processing other key {}", key);
        if OTHER_OPERATOR_KEYS.contains(key){
            match key {
                KeyName::RollDown => Stack::roll_down(),
                // KeyName::Orange => {self.orange = !self.orange; info!("*.     self.orange: {} ", self.orange);},
                KeyName::XswapY => Stack::swapxy(),
                // _ => panic!("process_calculate_key: unknown other key: {:?}", key),
                _=> info!("////////////// other key: {}", key),
            };
            
        }
    }
}