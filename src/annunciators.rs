// #[derive(Copy, Clone)]
use spin::Mutex;


#[derive(Copy, Clone)]
pub enum AngleType {Degree, Rad}//, Grad,}


#[derive(Copy, Clone)]
pub struct Annunciators{
    menu_updown: bool,
    shifted:bool,
    angle_type: AngleType,
}

pub static ANNUNCIATORS: Mutex<Annunciators> = Mutex::new(Annunciators{
                                                            shifted: false,
                                                            menu_updown:true,
                                                            angle_type:AngleType::Rad}
                                                        );

impl Annunciators{
    pub fn new()->Annunciators{
        Self{
            menu_updown: true,
            shifted: true,
            angle_type: AngleType::Degree

        }
    }

    pub fn set_shifted(self, shifted: bool){
        ANNUNCIATORS.lock().shifted = shifted;
    }

    pub fn show_shifted_icon(self)->bool{
        ANNUNCIATORS.lock().shifted
    }

    // pub fn set_menu_updown(visible: bool) {
    //     ANNUNCIATORS.lock().menu_updown = visible;
    // }

    pub fn get_menu_updown(self)->bool {
        ANNUNCIATORS.lock().menu_updown
    }

    // pub fn set_angle_type(angle_type: AngleType){
    //     ANNUNCIATORS.lock().angle_type = angle_type;
    // }

    pub fn get_angle_type(self)->AngleType{
        ANNUNCIATORS.lock().angle_type
    }

}


