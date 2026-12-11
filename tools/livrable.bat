@echo off
rem Livrable Windows : binaire de release, puis installateur NSIS si cargo-packager est installé.
cd /d "%~dp0.."
cargo build --release || goto fin
where cargo-packager >nul 2>nul && cargo packager --release --formats nsis
:fin
pause
