// #![no_std]
use core::panic;
use defmt::info;

use crate::keyboard::{KeyName, OTHER_OPERATOR_KEYS};
use crate::keyboard::{BINARY_OPERATOR_KEYS, UNARY_OPERATOR_KEYS};
use libm::{ceil, cos, fabs, floor, fmod, log, log10, pow, round, sin, sqrt, tan};
use crate::stack::Stack;
use crate::stack::STACK;

pub struct Calculate {//<'a>
    // temp_stack = 

    // stack: &'a mut [f64;4],
}



impl <'a>Calculate{

    pub fn new()->Self{
        Self{
            // stack: stack,    
        }
    }

    pub fn rolldown(&mut self){
       let mut stack  = Stack::get_all();
        let x = stack.0;
        stack.0 = stack.1;
        stack.1 = stack.2;
        stack.2 = stack.3;
        stack.3 = x;
        Stack::set_all(stack.0, stack.1, stack.2, stack.3, stack.4, stack.5);  
    }
    pub fn pop(&mut self)->f64{
       let mut stack  = Stack::get_all();
        let x = stack.0;
        stack.0 = stack.1;
        stack.1 = stack.2;
        stack.2 = stack.3;
        Stack::set_all(stack.0, stack.1, stack.2, stack.3, stack.4, stack.5);  
        x
    }
    pub fn swap_xy(&mut self){
        let mut stack  = Stack::get_all();
        let x = stack.0;
        stack.0 = stack.1;
        stack.1 = x;
        Stack::set_all(stack.0, stack.1, stack.2, stack.3, stack.4, stack.5);   
    }


    // If value is Some(), push it onto the stack.
    // otherwise, just push the stack, duplicating x into y
    pub fn push(&mut self, value: Option<f64>){
        // Take a value and push it onto the stack

        let mut stack  = Stack::get_all();
        stack.3 = stack.2;
        stack.2 = stack.1;
        stack.1 = stack.0;
        if value.is_some(){
            stack.0 = value.unwrap();
        }
        Stack::set_all(stack.0, stack.1, stack.2, stack.3, stack.4, stack.5);  
    }

    // call this when number entering ends with the application of a function:
    // It puts entered number in x, all else stays the same.

    pub fn enter(&mut self, value: Option<f64>){
        let mut stack = Stack::get_all();
         if value.is_some(){
            stack.0 = value.unwrap();
            Stack::set_all(stack.0, stack.1, stack.2, stack.3, stack.4, stack.5);
         }
    }

    pub fn process_binary_operator(&mut self, key: KeyName){      // puts result on s tack
        info!("process_calculate_key: {}", key);    

        let mut stack  = Stack::get_all();
        info!("! x = {}, y = {}, z = {}, t = {}", stack.0, stack.1, stack.2, stack.3);

        if BINARY_OPERATOR_KEYS.contains(key){
            let x = stack.0;
            let y = stack.1;
            info!("x = {}, y= {}", x, y);
            let result = match key {
                KeyName::Plus => y + x,
                KeyName::Minus => y - x,
                KeyName::Multiply => y * x,
                KeyName::Divide => y / x,
                _ => panic!("process_calculate_key: unknown operator key: {:?}", key),
            }; 
            info!("BINARY_OPERATOR_KEYS Result = {}", result);
            stack.0 = result;
            stack.1 = stack.2;
            stack.2 = stack.3;  
            info!("> x = {}, y = {}, z = {}, t = {}", stack.0, stack.1, stack.2, stack.3);

            Stack::set_all(stack.0, stack.1, stack.2, stack.3, stack.4, stack.5);
            return;
        } //else if key == KeyName::RollDown{
        //     info!("Rolling down");
        //     let s: f64 = stack.0;
        //     stack.0 = stack.1;
        //     stack.1 = stack.2;
        //     stack.2 = stack.3;
        //     stack.3 = s;
        //     Stack::set_all(stack.0, stack.1, stack.2, stack.3, stack.4, stack.5);  
        // }
 
        // info!("x = {}, y = {}, z = {}, t = {}, after", stack.0, stack.1, stack.2, stack.3);
        
    }
    pub fn process_unary_operator(&mut self, key: KeyName){
        info!("Process unary operator: {}", key);
        if UNARY_OPERATOR_KEYS.contains(key) {
            let x = Stack::get_x();
            let result = match key{
                KeyName::Ln => log(x),
                KeyName::Log => log10(x),
                KeyName::Invert =>  1.0/x,
                KeyName::Sqrt => sqrt(x),
                KeyName::Cos => cos(x),
                KeyName::Sin => sin(x),
                KeyName::Tan => tan(x),
                KeyName::PlusMinus => -x,
                _ => panic!("process_calculate_key: unknown operator key: {:?}", key),
            };
            Stack::set_x(result);

        };     
    }

    pub fn process_other_key(&mut self, key: KeyName){
        info!("Processing other key {}", key);
        if OTHER_OPERATOR_KEYS.contains(key){
            match key {
                KeyName::RollDown => Stack::roll_down(),
                KeyName::XswapY => Stack::swapxy(),
                _ => panic!("process_calculate_key: unknown other key: {:?}", key),
            };
            
        }
    }
}