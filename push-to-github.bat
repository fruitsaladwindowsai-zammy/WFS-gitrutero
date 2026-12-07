@echo off
REM GitRutero - Push to GitHub script
REM Run this after creating the GitHub repository at https://github.com/new

echo.
echo ============================================
echo GitRutero - Push to GitHub
echo ============================================
echo.

REM Check if we're in a git repo
if not exist ".git" (
    echo Error: Not a git repository. Run 'git init' first.
    pause
    exit /b 1
)

REM Stage all files
echo Staging files...
git add -A

REM Check status
echo.
echo Git status:
git status

REM Prompt for commit message
echo.
set /p COMMIT_MSG="Enter commit message (or press Enter for default): "
if "%COMMIT_MSG%"=="" set COMMIT_MSG=Initial commit: GitRutero - Rust Git & GitHub Desktop client

echo.
echo Committing...
git commit -m "%COMMIT_MSG%"

REM Check if remote exists
echo.
echo Checking for remote 'origin'...
git remote get-url origin 2>nul
if %errorlevel% neq 0 (
    echo.
    echo No remote 'origin' found.
    echo Please create a repository at https://github.com/new first.
    echo Then run: git remote add origin https://github.com/fruitsaladwindowsai-zammy/WFS-gitrutero.git
    pause
    exit /b 1
)

REM Push to GitHub
echo.
echo Pushing to GitHub...
git push -u origin main

echo.
echo ============================================
echo Done! Your repository is now on GitHub.
echo ============================================
pause