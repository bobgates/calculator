// #[derive(Copy, Clone)]
use spin::Mutex;

#[derive(Copy, Clone)]
pub struct AnnunciatorStruct{
    shifted:bool,
}

pub static ANNUNCIATORS: Mutex<AnnunciatorStruct> = Mutex::new(AnnunciatorStruct{
                                                            shifted: false});

impl AnnunciatorStruct{
    pub fn new()->AnnunciatorStruct{
        Self{
            shifted: false,
        }
    }

    pub fn set_shifted( shifted: bool){
        ANNUNCIATORS.lock().shifted = shifted;
    }

    pub fn get_shifted(self)->bool{
        ANNUNCIATORS.lock().shifted
    }



}


