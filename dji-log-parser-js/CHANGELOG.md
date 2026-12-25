# Changelog

Changes of the `dji-log-parser-js` package, the JavaScript bindings of `dji-log-parser`. Each version binds the `dji-log-parser` of the same version: the changes of the records, frames and details are in [its changelog](../dji-log-parser/CHANGELOG.md).

## [Unreleased]

## [0.10.0] - 2026-12-25

### Breaking changes

- The dates no longer have the zeros that end their fraction of a second: `09:14:05.36Z` in place of `09:14:05.360Z`. They are still ISO 8601, read by `new Date()`.
- More flight modes, drone types and product types have a name instead of their number, from `dji-log-parser` 0.10.0.

### Added

- Frames: `app.status` and `app.statusLevel`, `camera.continuesSeries`, and the buttons of the remote controller in the logs without RC records, from `dji-log-parser` 0.10.0.
- Records: `Camera.photoState`, and `RCDisplayField.isShutterPressed`, `isC1Pressed` and `isC2Pressed`, from `dji-log-parser` 0.10.0.

### Fixed

- Frames: the photos of the bursts and exposure brackets, the battery cells of the Matrice 4D series and the battery temperature of the logs before version 8, from `dji-log-parser` 0.10.0.

## [0.9.0] - 2026-12-12

### Added

- Frames: `adsb`, the manned aircraft received by ADS-B, from `dji-log-parser` 0.9.0.

### Fixed

- Frames: the OSD records at 0 s before the first Custom record make one frame, from `dji-log-parser` 0.9.0.

## [0.8.0] - 2026-12-03

### Added

- `fetchKeychains` tries the departments of the DJI apps when the DJI API rejects the department of the log.
- `isTruncated` tells the logs that end before their details, read up to the end of the file.

## [0.6.0] - 2026-11-28

### Breaking changes

- The package is built from the web target of wasm-pack, with the wasm inlined: its file is `dji_log_parser_js.js` instead of `.mjs`, and it has no default export anymore.
- Errors are `Error` objects instead of strings, and invalid keychains throw an error instead of panicking.
- The types use `Symbol.dispose`: TypeScript needs the `esnext` library or `skipLibCheck`.

## [0.5.2] - 2024-08-01

### Added

- The JS bindings work in browsers.

## [0.5.0] - 2024-07-15

First release, on npm: https://www.npmjs.com/package/dji-log-parser-js

### Added

- NodeJS bindings.
