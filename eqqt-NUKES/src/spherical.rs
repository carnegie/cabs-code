

/*
var R = 6371e3; // metres
var φ1 = lat1.toRadians();
var φ2 = lat2.toRadians();
var Δφ = (lat2-lat1).toRadians();
var Δλ = (lon2-lon1).toRadians();

var a = Math.sin(Δφ/2) * Math.sin(Δφ/2) +
        Math.cos(φ1) * Math.cos(φ2) *
        Math.sin(Δλ/2) * Math.sin(Δλ/2);
var c = 2 * Math.atan2(Math.sqrt(a), Math.sqrt(1-a));

var d = R * c;
*/


#[derive(Clone, Copy)]
pub struct Coord {
	pub lat: f64, pub lon: f64
}

/// Great-circle distance between two points on a sphere.
/// Input coordinates and output distance are all in degrees.
pub fn gc_dist(a: Coord, b: Coord) -> f64 {
	let lat1 = a.lat.to_radians();
	let lat2 = b.lat.to_radians();
	let delta_lat = (b.lat - a.lat).to_radians();
	let delta_lon = (b.lon - a.lon).to_radians();

	let a = (delta_lat / 2.0).sin() * (delta_lat / 2.0).sin() +
			lat1.cos() * lat2.cos() *
			(delta_lon / 2.0).sin() * (delta_lon / 2.0).sin();

	let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());

	c.to_degrees()
}


/// For forward-azimuth, the first coordinate is the starting/reference point and the second
/// coordinate the destination point towards which the calculated angle will be pointing to.
/// For back-azimuth, simply reverse the ordering of the two input arguments.
#[allow(unused)]
pub fn azimuth(a: Coord, b: Coord) -> f64 {
	let (lat1, lon1) = (a.lat.to_radians(), a.lon.to_radians());
	let (lat2, lon2) = (b.lat.to_radians(), b.lon.to_radians());

	let y = (lon2 - lon1).sin() * lat2.cos();
	let x = lat1.cos() * lat2.sin() - lat1.sin() * lat2.cos() * (lon2 - lon1).cos();
	let a = y.atan2(x);

	a.to_degrees()
}



/*
var y = Math.sin(λ2-λ1) * Math.cos(φ2);
var x = Math.cos(φ1)*Math.sin(φ2) -
        Math.sin(φ1)*Math.cos(φ2)*Math.cos(λ2-λ1);
var brng = Math.atan2(y, x).toDegrees();
*/




#[test]
fn gc_dist_test() {
	let a = Coord { lat: 0.0, lon: 0.0 };
	let b = Coord { lat: 0.0, lon: 0.0 };

	println!("dist: {}", gc_dist(a, b));
}
