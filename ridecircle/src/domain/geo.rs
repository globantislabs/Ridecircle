//! Geodesy and map projection helpers. Pure functions only.

/// Earth radius in kilometers (mean).
const EARTH_RADIUS_KM: f64 = 6371.0;

/// Great-circle distance between two WGS84 points, in kilometers (haversine).
pub fn haversine_km(lat1: f64, lng1: f64, lat2: f64, lng2: f64) -> f64 {
    let rad = std::f64::consts::PI / 180.0;
    let d_lat = (lat2 - lat1) * rad;
    let d_lng = (lng2 - lng1) * rad;
    let a = (d_lat / 2.0).sin().powi(2)
        + lat1.to_radians().cos() * lat2.to_radians().cos() * (d_lng / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().clamp(0.0, 1.0).asin();
    EARTH_RADIUS_KM * c
}

/// Estimated travel time in whole minutes for a distance at an average speed.
/// A non-positive speed yields `None` (callers decide the fallback).
pub fn eta_minutes(distance_km: f64, avg_speed_kmh: f64) -> Option<u32> {
    if avg_speed_kmh <= 0.0 || !distance_km.is_finite() || distance_km < 0.0 {
        return None;
    }
    Some((distance_km / avg_speed_kmh * 60.0).round() as u32)
}

/// Initial bearing from point A to point B, in degrees 0..360 (0 = north).
#[allow(dead_code)] // tested compass helper; used by future bearing UI
pub fn bearing_deg(lat1: f64, lng1: f64, lat2: f64, lng2: f64) -> f64 {
    let rad = std::f64::consts::PI / 180.0;
    let phi1 = lat1 * rad;
    let phi2 = lat2 * rad;
    let d_lambda = (lng2 - lng1) * rad;
    let y = d_lambda.sin() * phi2.cos();
    let x = phi1.cos() * phi2.sin() - phi1.sin() * phi2.cos() * d_lambda.cos();
    let deg = y.atan2(x) / rad;
    (deg + 360.0).rem_euclid(360.0)
}

/// Axis-aligned geographic bounding box used by the offline SVG map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MapBounds {
    pub min_lat: f64,
    pub max_lat: f64,
    pub min_lng: f64,
    pub max_lng: f64,
}

impl MapBounds {
    /// Smallest bounds containing every point. `None` when `points` is empty.
    pub fn from_points(points: &[(f64, f64)]) -> Option<Self> {
        let first = *points.first()?;
        let mut b = MapBounds {
            min_lat: first.0,
            max_lat: first.0,
            min_lng: first.1,
            max_lng: first.1,
        };
        for (lat, lng) in points.iter().skip(1) {
            b.min_lat = b.min_lat.min(*lat);
            b.max_lat = b.max_lat.max(*lat);
            b.min_lng = b.min_lng.min(*lng);
            b.max_lng = b.max_lng.max(*lng);
        }
        Some(b)
    }

    /// Grow the box by a percentage on every side so markers never touch edges.
    pub fn padded(&self, pct: f64) -> Self {
        let lat_pad = ((self.max_lat - self.min_lat).max(0.0005)) * pct;
        let lng_pad = ((self.max_lng - self.min_lng).max(0.0005)) * pct;
        MapBounds {
            min_lat: self.min_lat - lat_pad,
            max_lat: self.max_lat + lat_pad,
            min_lng: self.min_lng - lng_pad,
            max_lng: self.max_lng + lng_pad,
        }
    }

    /// Expand (only outward) to include a single point.
    #[allow(dead_code)] // bounds helper for future pan/zoom
    pub fn include(&mut self, lat: f64, lng: f64) {
        self.min_lat = self.min_lat.min(lat);
        self.max_lat = self.max_lat.max(lat);
        self.min_lng = self.min_lng.min(lng);
        self.max_lng = self.max_lng.max(lng);
    }

    /// Equirectangular projection into an SVG viewport of `width` x `height`.
    /// Returns `(x, y)` with `y` growing downward.
    pub fn project(&self, lat: f64, lng: f64, width: f64, height: f64) -> (f64, f64) {
        let lat_span = (self.max_lat - self.min_lat).max(1e-9);
        let lng_span = (self.max_lng - self.min_lng).max(1e-9);
        let x = (lng - self.min_lng) / lng_span * width;
        let y = (self.max_lat - lat) / lat_span * height;
        (x, y)
    }

    /// Total route length in kilometers along the given polyline of stops.
    pub fn route_length_km(points: &[(f64, f64)]) -> f64 {
        points
            .windows(2)
            .map(|w| haversine_km(w[0].0, w[0].1, w[1].0, w[1].1))
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() < tol
    }

    #[test]
    fn one_degree_latitude_is_about_111km() {
        let d = haversine_km(0.0, 0.0, 1.0, 0.0);
        assert!(close(d, 111.19, 0.2), "got {d}");
    }

    #[test]
    fn zero_distance_for_same_point() {
        let d = haversine_km(52.52, 13.405, 52.52, 13.405);
        assert!(d.abs() < 1e-9);
    }

    #[test]
    fn eta_scales_with_speed() {
        assert_eq!(eta_minutes(60.0, 60.0), Some(60));
        assert_eq!(eta_minutes(30.0, 60.0), Some(30));
        assert_eq!(eta_minutes(10.0, 0.0), None);
        assert_eq!(eta_minutes(-1.0, 60.0), None);
    }

    #[test]
    fn bearing_is_north_east_south_west() {
        assert!(close(bearing_deg(0.0, 0.0, 1.0, 0.0), 0.0, 0.01), "north");
        assert!(close(bearing_deg(0.0, 0.0, 0.0, 1.0), 90.0, 0.01), "east");
        assert!(close(bearing_deg(0.0, 0.0, -1.0, 0.0), 180.0, 0.01), "south");
        assert!(close(bearing_deg(0.0, 0.0, 0.0, -1.0), 270.0, 0.01), "west");
    }

    #[test]
    fn bounds_fit_points_and_pad() {
        let pts = vec![(10.0, 20.0), (12.0, 22.0)];
        let b = MapBounds::from_points(&pts).unwrap();
        assert_eq!(b.min_lat, 10.0);
        assert_eq!(b.max_lat, 12.0);
        let p = b.padded(0.1);
        assert!(p.min_lat < b.min_lat && p.max_lat > b.max_lat);
        assert!(MapBounds::from_points(&[]).is_none());
    }

    #[test]
    fn projection_maps_corners() {
        let b = MapBounds {
            min_lat: 0.0,
            max_lat: 10.0,
            min_lng: 0.0,
            max_lng: 10.0,
        };
        let (x0, y0) = b.project(10.0, 0.0, 100.0, 50.0);
        let (x1, y1) = b.project(0.0, 10.0, 100.0, 50.0);
        assert!(close(x0, 0.0, 1e-6) && close(y0, 0.0, 1e-6));
        assert!(close(x1, 100.0, 1e-6) && close(y1, 50.0, 1e-6));
        let (xm, ym) = b.project(5.0, 5.0, 100.0, 50.0);
        assert!(close(xm, 50.0, 1e-6) && close(ym, 25.0, 1e-6));
    }

    #[test]
    fn route_length_sums_segments() {
        // Two segments of ~111.19 km each.
        let pts = vec![(0.0, 0.0), (1.0, 0.0), (2.0, 0.0)];
        let d = MapBounds::route_length_km(&pts);
        assert!(close(d, 222.39, 0.4), "got {d}");
        assert!(close(MapBounds::route_length_km(&[(1.0, 1.0)]), 0.0, 1e-9));
    }
}
