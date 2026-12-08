
#!/usr/bin/env python3

import subprocess
import json
from collections import defaultdict
from datetime import datetime

EXCLUDED_FILES = {"csg/src/nohup.out", "casino.log", "generated_assets/atlas.json", "Cargo.lock", "atlas.json", "built_assets/atlas.json"}

def git(*args):
    return subprocess.check_output(
        ["git", *args],
        text=True,
        errors="replace"
    )


def main():
    raw = git(
        "log",
        "--all",
        "--no-renames",
        "--format=COMMIT|%H|%an|%ae|%s|%aI",
        "--numstat"
    )

    commits = []
    current = None
    files = {}

    for line in raw.splitlines():
        if line.startswith("COMMIT|"):
            if current:
                commits.append(current)

            _, sha, name, email, subject, date = line.split("|", 5)

            current = {
                "sha": sha,
                "author": name,
                "email": email,
                "subject": subject,
                "date": date,
                "insertions": 0,
                "deletions": 0,
                "files": 0,
                "filestats": {}
            }

        elif current and line.strip():
            parts = line.split("\t")

            if len(parts) != 3:
                continue

            added, deleted, filename = parts

            # Binary files have '-' instead of line counts.
            if added == "-" or deleted == "-" or filename in EXCLUDED_FILES:
                continue

            current["insertions"] += int(added)
            current["deletions"] += int(deleted)
            current["files"] += 1

            if filename not in files:
                files[filename] = {"total_insertions": 0, "total_deletions": 0, "by_user": {}}
            
            if current["email"] not in files[filename]["by_user"]:
                files[filename]["by_user"][current["email"]] = {"insertions": 0, "deletions": 0}
            
            files[filename]["total_insertions"] += int(added)
            files[filename]["total_deletions"] += int(deleted)
            files[filename]["by_user"][current["email"]]["insertions"] += int(added)
            files[filename]["by_user"][current["email"]]["deletions"] += int(deleted)


    if current:
        commits.append(current)

    # Aggregate authors.
    authors = defaultdict(lambda: {
        "insertions": 0,
        "deletions": 0,
        "commits": 0,
        "changes": 0,
        "commit_list": [],
    })

    for commit in commits:
        author = authors[commit["email"]]

        changes = commit["insertions"] + commit["deletions"]

        author["insertions"] += commit["insertions"]
        author["deletions"] += commit["deletions"]
        author["changes"] += changes
        author["commits"] += 1
        author["commit_list"].append(commit)

    # Global commit ranking.
    commits.sort(
        key=lambda c: c["insertions"] + c["deletions"],
        reverse=True
    )

    # Author ranking.
    ranked_authors = sorted(
        authors.items(),
        key=lambda a: a[1]["changes"],
        reverse=True
    )

    def print_commit(commit, indent=""):
        total = commit["insertions"] + commit["deletions"]

        print(
            f"{indent}{total:>10,} changes | "
            f"+{commit['insertions']:,} "
            f"-{commit['deletions']:,} | "
            f"{commit['sha'][:10]} | "
            f"{commit['subject']}"
        )

    print("\n" + "=" * 100)
    print("AUTHOR LEADERBOARD")
    print("=" * 100)

    for rank, (email, author) in enumerate(ranked_authors, 1):
        print(
            f"\n{rank:>3}. {author['commit_list'][0]['author']} "
            f"<{email}>"
        )
        print(
            f"     {author['changes']:>12,} total changes | "
            f"+{author['insertions']:,} "
            f"-{author['deletions']:,} | "
            f"{author['commits']} commits"
        )

    print("\n" + "=" * 100)
    print("PER-AUTHOR COMMIT BREAKDOWN")
    print("=" * 100)

    for email, author in ranked_authors:
        print(f"\n{author['commit_list'][0]['author']} ({email})")

        author["commit_list"].sort(
            key=lambda c: c["insertions"] + c["deletions"],
            reverse=True
        )

        for commit in author["commit_list"]:
            print_commit(commit, "    ")

    print("\n" + "=" * 100)
    print("GLOBAL COMMIT LEADERBOARD")
    print("=" * 100)

    for rank, commit in enumerate(commits, 1):
        print(f"{rank:>3}. ", end="")
        print_commit(commit)

    print("\n" + "=" * 100)
    print("FILE LEADERBOARD")
    print("=" * 100)

    ranked_files = sorted(files.items(), key=lambda f: f[1]["total_insertions"] + f[1]["total_deletions"], reverse=True)

    for rank, file in enumerate(ranked_files, 1):
        print(f"{rank:>3}. \t{file[0]} | +{file[1]['total_insertions']} -{file[1]['total_deletions']} | {len(file[1]['by_user'])} user{'s' if len(file[1]['by_user']) != 1 else ''}")
        sorted_by_user = sorted(file[1]["by_user"].items(), key=lambda f: f[1]["insertions"] + f[1]["deletions"], reverse=True)

        for user_rank, user in enumerate(sorted_by_user, 1):
            print(f"\t\t-{user_rank:>3}. \t{user[0]} | +{user[1]['insertions']} -{user[1]['deletions']}")


if __name__ == "__main__":
    main()
