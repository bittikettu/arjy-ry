@echo off
rem Usage: create-book-pdf.bat [YYYY-MM-DD | all [YYYY] | path\to\document.adoc]
setlocal EnableExtensions DisableDelayedExpansion
pushd "%~dp0" || exit /b 1
set "TARGET=%~1"
if not defined TARGET set "TARGET=all"
set "YEAR=%~2"
set "IMAGE="
for /f "usebackq tokens=1,* delims==" %%A in ("container.conf") do if "%%A"=="container" set "IMAGE=%%B"
if not defined IMAGE (
    echo Missing container= image in container.conf 1>&2
    goto fail
)
if /i "%TARGET%"=="all" goto all
if /i "%~x1"==".adoc" goto document
rem Accept the same YYYY-MM-DD date format as the shell script.
echo(%TARGET%| findstr /r /x "[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]" >nul
if errorlevel 1 goto usage
set "SOURCE=meetings/%TARGET:~0,4%/%TARGET%*.adoc"
goto render
:document
set "SOURCE=%TARGET:\=/%"
goto render
:all
if not defined YEAR for /f "delims=" %%Y in ('dir /b /ad /o-n "meetings" 2^>nul ^| findstr /r /x "[0-9][0-9][0-9][0-9]"') do if not defined YEAR set "YEAR=%%Y"
echo(%YEAR%| findstr /r /x "[0-9][0-9][0-9][0-9]" >nul
if errorlevel 1 goto usage
set "SOURCE=meetings/%YEAR%/????-??-??*.adoc"
:render
if not exist "%SOURCE%" (
    echo No documents match %SOURCE% 1>&2
    goto fail
)
docker image inspect "%IMAGE%" >nul 2>&1
if errorlevel 1 (
    echo Building Docker image %IMAGE% 1>&2
    docker build -t "%IMAGE%" . || goto fail
)
if not exist build mkdir build
if not exist build goto fail
rem Asciidoctor expands the meeting glob inside the container.
docker run --rm --volume "%CD%:/documents:ro" --volume "%CD%/build:/output" --workdir /documents "%IMAGE%" asciidoctor-pdf --failure-level ERROR -r asciidoctor-mathematical -r asciidoctor-diagram -a source-highlighter=pygments -a allow-uri-read -a mermaid -D /output "%SOURCE%"
set "RESULT=%errorlevel%"
popd
exit /b %RESULT%
:usage
echo Usage: create-book-pdf.bat [YYYY-MM-DD ^| all [YYYY] ^| path\to\document.adoc] 1>&2
:fail
popd
exit /b 1
