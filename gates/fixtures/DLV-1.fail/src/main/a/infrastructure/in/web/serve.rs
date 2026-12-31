use crate::a::application::pay::pay;
use crate::a::application::refund::refund;

fn serve() {
    pay();
    refund();
}
