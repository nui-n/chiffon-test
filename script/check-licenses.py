#!/usr/bin/env python3
"""Validate workspace license declarations and license files."""

import json
import os
import posixpath
import subprocess
import sys
from pathlib import Path

try:
    import tomllib
except ModuleNotFoundError:
    raise SystemExit("Error: cannot import tomllib.")

EXPECTED_LICENSE = "Apache-2.0"


def fail(message: str) -> None:
    raise SystemExit(f"Error: {message}")


def read_toml(path: Path) -> dict:
    try:
        with path.open("rb") as file:
            return tomllib.load(file)
    except (OSError, tomllib.TOMLDecodeError) as error:
        fail(f"cannot read {path}: {error}")


def run_command(args: list[str], cwd: Path | None = None) -> str:
    try:
        return subprocess.check_output(
            args,
            cwd=cwd,
            text=True,
            stderr=subprocess.PIPE,
        )
    except OSError as error:
        fail(f"cannot execute {args[0]}: {error}")
    except subprocess.CalledProcessError as error:
        message = error.stderr.strip()
        fail(f"{args[0]} failed: {message}")


def get_workspace() -> tuple[Path, dict, list[Path]]:
    root = Path(
        run_command(["git", "rev-parse", "--show-toplevel"]).strip()
    )

    # Obtain workspace metadata and member manifests
    try:
        metadata = json.loads(
            run_command(
                ["cargo", "metadata", "--format-version", "1", "--no-deps"],
                cwd=root,
            )
        )
    except json.JSONDecodeError as error:
        fail(f"invalid cargo metadata: {error}")

    manifest = read_toml(root / "Cargo.toml")

    member_ids = set(metadata["workspace_members"])
    members = [
        Path(package["manifest_path"])
        for package in metadata["packages"]
        if package["id"] in member_ids
    ]

    resolved_root = root.resolve()

    for member in members:
        if not member.resolve().is_relative_to(resolved_root):
            fail(f"workspace member is outside the repository: {member}")

    return root, manifest, members


def check_cargo_licenses(
    manifest: dict,
    members: list[Path],
    root: Path,
    errors: list[str],
) -> None:
    # Check the workspace
    workspace_package = manifest.get("workspace", {}).get("package", {})

    if workspace_package.get("license") != EXPECTED_LICENSE:
        errors.append(f'workspace.package.license must be "{EXPECTED_LICENSE}".')

    if "license-file" in workspace_package:
        errors.append("workspace.package must not declare license-file.")

    # Check the member crates
    for manifest_path in members:
        crate_manifest = read_toml(manifest_path)
        package_config = crate_manifest.get("package", {})
        relative_path = manifest_path.relative_to(root)

        license_config = package_config.get("license")

        # Require workspace license inheritance
        if not (
            isinstance(license_config, dict) and license_config.get("workspace") is True
        ):
            errors.append(f"{relative_path}: package.license.workspace must be true.")

        # Disallow license-file
        if "license-file" in package_config:
            errors.append(f"{relative_path}: package.license-file is not allowed.")


def check_license_files(
    root: Path,
    members: list[Path],
    errors: list[str],
) -> None:
    root_license = root / "LICENSE"

    # Check the workspace
    if not root_license.is_file() or root_license.is_symlink():
        errors.append("root LICENSE must be a regular file.")
        return

    # Check the member crates
    for manifest_path in members:
        crate_dir = manifest_path.parent

        if crate_dir == root:
            continue

        license_path = crate_dir / "LICENSE"
        relative_path = license_path.relative_to(root)
        expected_target = posixpath.relpath(
            "LICENSE",
            crate_dir.relative_to(root).as_posix()
        )

        if not license_path.is_symlink():
            errors.append(f"{relative_path} must be a symlink.")
            continue

        actual_target = os.readlink(license_path)

        if os.name == "nt":
            actual_target = actual_target.replace("\\", "/")

        if actual_target != expected_target:
            errors.append(
                f"{relative_path} must point to {expected_target!r}, "
                f"got {actual_target!r}."
            )

        if not license_path.is_file():
            errors.append(f"{relative_path} is broken.")


def main() -> None:
    root, manifest, members = get_workspace()
    errors: list[str] = []

    check_cargo_licenses(manifest, members, root, errors)
    check_license_files(root, members, errors)

    if errors:
        print("\n".join(f"Error: {error}" for error in errors), file=sys.stderr)
        raise SystemExit(1)

    print("License checks passed.")


if __name__ == "__main__":
    main()
