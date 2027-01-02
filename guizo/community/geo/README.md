# rattle-geo

Pure-Rattle **WGS-84 Geospatial Indexing & Geodesic Geometry** library providing Base32 `Geohash` (+ 8-neighbor ring), slippy-tile Morton `QuadKey`, Haversine & Vincenty WGS-84 ellipsoid distances, initial bearings, Ramer-Douglas-Peucker polyline simplification, and Ray-Casting Point-in-Polygon geofencing.

## Highlights
- **Spatial Indexing**: Base32 `geohash_encode` / `geohash_decode_bbox` (`1..=12` chars) with 8-direction neighbor expansion (`geohash_neighbors`) and zoom `1..=23` Web Mercator `quadkey_encode` / `quadkey_decode`.
- **WGS-84 Geodesics**: Fast spherical `haversine_distance_m`, sub-millimeter iterative WGS-84 oblate-spheroid `vincenty_distance_m`, and initial compass bearing.
- **Geofencing & Polylines**: Even-odd ray-casting `GeoPolygon::contains` and perpendicular-distance `douglas_peucker_simplify`.

## License
Apache-2.0
