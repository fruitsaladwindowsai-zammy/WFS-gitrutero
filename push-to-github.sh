#!/bin/bash
# GitRutero - Push to GitHub script
# Run this after creating the GitHub repository at https://github.com/new

set -e

echo ""
echo "============================================"
echo "GitRutero - Push to GitHub"
echo "============================================"
echo ""

# Check if we're in a git repo
if [ ! -d ".git" ]; then
    echo "Error: Not a git repository. Run 'git init' first."
    exit 1
fi

# Stage all files
echo "Staging files..."
git add -A

# Check status
echo ""
echo "Git status:"
git status

# Prompt for commit message
echo ""
read -p "Enter commit message (or press Enter for default): " COMMIT_MSG
if [ -z "$COMMIT_MSG" ]; then
    COMMIT_MSG="Initial commit: GitRutero - Rust Git & GitHub Desktop client"
fi

echo ""
echo "Committing..."
git commit -m "$COMMIT_MSG"

# Check if remote exists
echo ""
echo "Checking for remote 'origin'..."
if ! git remote get-url origin 2>/dev/null; then
    echo ""
    echo "No remote 'origin' found."
    echo "Please create a repository at https://github.com/new first."
    echo "Then run: git remote add origin https://github.com/fruitsaladwindowsai-zammy/WFS-gitrutero.git"
    exit 1
fi

# Push to GitHub
echo ""
echo "Pushing to GitHub..."
git push -u origin main

echo ""
echo "============================================"
echo "Done! Your repository is now on GitHub."
echo "============================================"