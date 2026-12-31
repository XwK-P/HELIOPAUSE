@echo off
rem Runs the benchmark with both graphics interfaces of Windows, and puts everything it finds into one file.
rem Whatever is written behind the name goes to the program.
setlocal
title HELIOPAUSE speed test
cd /d "%~dp0"
set "NO_COLOR=1"
set "more=%*"
set "result=heliopause-result.txt"
set "found=program\found"
if not exist program\heliopause.exe goto packed

echo HELIOPAUSE speed test
echo.
echo It fires a rocket engine on your whole screen, eight times, and takes about ten minutes.
echo Each time the screen may stay black for a while first.
echo Please touch neither mouse nor keyboard until a text opens.
echo.
if exist "%found%" rmdir /s /q "%found%"
mkdir "%found%" 2>nul
if not exist "%found%" goto locked
call :measure vulkan
call :measure dx12
echo Writing the result ...
call :write > "%result%" 2>&1 || goto locked
echo.
echo Done. The result is in %result%, beside this program.
if not defined CI start "" notepad "%result%"
exit /b 0

:packed
echo Please unpack the whole zip first: click it with the right button, choose "Extract All",
echo and start this again from the folder that opens.
pause
exit /b 1

:locked
echo Nothing can be saved in this folder. Please move it to the desktop and start this again from there.
pause
exit /b 1

:measure
echo Measuring with %1 ...
set "WGPU_BACKEND=%1"
program\heliopause.exe --benchmark-both --silent --out "%found%\%1" %more% > "%found%\%1.log" 2>&1
set "code=%errorlevel%"
set "ended_%1=%code%"
if exist "%found%\%1\benchmark.txt" if "%code%"=="0" exit /b 0
echo   That stopped early. Once more, without a window ...
program\heliopause.exe --benchmark-both --silent --no-window --out "%found%\%1-no-window" %more% > "%found%\%1-no-window.log" 2>&1
set "again_%1=%errorlevel%"
exit /b 0

:write
echo HELIOPAUSE speed test. Free run: as fast as it goes. Steady 60: with the work that a picture has at 60 a second.
echo.
for %%f in (vulkan vulkan-no-window dx12 dx12-no-window) do if exist "%found%\%%f\benchmark.txt" findstr /b /c:"Recommended  " /c:"Minimum  " /c:"Ultra  " /c:"Check  " "%found%\%%f\benchmark.txt"
if not "%ended_vulkan%"=="0" echo Vulkan stopped early with %ended_vulkan%, and without a window it ended with %again_vulkan%.
if not "%ended_dx12%"=="0" echo Direct3D 12 stopped early with %ended_dx12%, and without a window it ended with %again_dx12%.
echo.
powershell -NoProfile -NonInteractive -Command "Get-CimInstance Win32_VideoController | ForEach-Object { 'Graphics   ' + $_.Name + ', driver ' + $_.DriverVersion + ', screen ' + $_.CurrentHorizontalResolution + ' x ' + $_.CurrentVerticalResolution }; 'Processor  ' + (Get-CimInstance Win32_Processor | Select-Object -First 1).Name.Trim(); 'Memory     {0:N0} GB' -f ((Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory / 1GB); 'System     ' + (Get-CimInstance Win32_OperatingSystem).Caption + ' ' + [Environment]::OSVersion.Version"
where nvidia-smi >nul 2>nul && nvidia-smi --query-gpu=name,driver_version,memory.total,power.limit,clocks.max.graphics --format=csv
for %%f in (vulkan vulkan-no-window dx12 dx12-no-window) do if exist "%found%\%%f.log" call :all %%f
exit /b 0

:all
echo.
echo ==== %1 ====
if exist "%found%\%1\benchmark.json" type "%found%\%1\benchmark.json"
type "%found%\%1.log"
exit /b 0
