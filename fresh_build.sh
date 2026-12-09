
#!/usr/bin/env bash

set -e

echo "Looking for untracked files"

untracked=$(git ls-files --others --exclude-standard)

if [[ -n "$untracked" ]]; then
    {
        echo "WARNING: The following untracked files will be deleted by git clean -fd:"
        echo
        printf '%s\n' "$untracked"
        echo
        echo "These files are not tracked by Git and may contain work you want to keep."
        echo "Review them carefully before proceeding."
    } | less

    read -r -p 'Type YES to proceed: ' confirmation

    if [[ "$confirmation" != "YES" ]]; then
        echo "Aborted."
        exit 1
    fi
fi

echo "Ensuring right toolchain"

rustup default nightly || {
    echo "ERROR: failed to set toolchain"
    exit 1
}

echo "Clean build artifacts"

cargo clean || {
    echo "ERROR: cargo clean failed."
    exit 1
}

echo "Clearing untracked files"

git clean -fd || {
    echo "ERROR: git clean -fd failed."
    exit 1
}

read -r -p 'Generate project files? [YES/NO] ' confirmation

if [[ "$confirmation" != "YES" ]]; then
    echo "All done!"
    exit 0
fi

echo "Generate project files"

sh generate.sh || {
    echo "ERROR: generate.sh failed."
    exit 1
}

read -r -p 'Generate cargo prebuilds? [YES/NO] ' confirmation

if [[ "$confirmation" != "YES" ]]; then
    echo "All done!"
    exit 0
fi


echo "Generating docs"

cargo doc || {
    echo "ERROR: Cargo docs build faild."
}

echo "Generating debug build"

cargo b || {
    echo "ERROR: Debug build failed."
    exit 1
}

echo "Generating release build"

cargo b --release || {
    echo "ERROR: Release build failed."
    exit 1
}

echo "All done!"
