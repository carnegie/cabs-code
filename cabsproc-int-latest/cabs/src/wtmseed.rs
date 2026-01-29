use crate::time::Span;
use crate::config::Tape;
use crate::config::Channel;


use std::collections::VecDeque;
use acqui::seed::writer::WritableFormat;
use acqui::util::rate::Rate;

use acqui::seed::meta2::{NetworkId, StationId};
use acqui::seed::base::{Network, StationBuilder, StreamBuilder, Volume};

use acqui::fdsn::ChannelKey;
use acqui::seed::meta::Quality;

use acqui::seed::writer::filename;

use acqui::seed::writer::OutDataStream;
use acqui::seed::writer::DataSectionWriter;

use std::rc::Rc;

// -------------------

fn output_stream(net: &str, stn: &str, loc: &str, chn: &str, rate: u32) -> OutDataStream {
    let format = &WritableFormat::Steim2;

    // setup channel
    let rate = Rate::from_freq(rate);

    let volume = Rc::new(Volume::new(12));

    let network = Network::new(&volume, NetworkId::new(net));
    let station = StationBuilder::new(&network, StationId::new(stn)).build().unwrap();

    let stream = StreamBuilder::new(&station, ChannelKey::new(loc, chn).unwrap());

    OutDataStream::from_builder(stream, Quality::D, rate, format)
}


use crate::time::TapeTimescale;

pub fn write(span: &Span, seq_number: usize, tape: &Tape, channel: &Channel, v: &mut VecDeque<i32>, rate: u32) {
    let scale = TapeTimescale::new(&tape.clock, &tape.epoch); // FIXME ugly

    if let Some(time) = scale.time(span.start) {
        let net = "DT";
        let stn = &tape.station_code;
        let loc = &channel.loc();
        let chn = &channel.output();
        //let dest = "output";
        println!("{net}.{stn}..{chn} {time}");

        // adding a span number would be cool as well
//        let (y, o) = time.yo();
//        let (h, m, _) = time.hms();
//        let dest = format!("output/span-{seq_number:04}.{y:04}.{o:03}.{h:02}.{m:02}");
        let dest = format!("output/span-{seq_number:04}");

        let stream = output_stream(net, stn, loc, chn, rate);
//        let config = AcquiMseedNaming::new(dest);
        let config = filename::CabsNamingConvention::new(dest);

        let mut writer = DataSectionWriter::new(&config, &stream, &time);
        let _ = writer.push(v);
    }
}
