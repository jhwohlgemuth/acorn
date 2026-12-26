// SPDX-License-Identifier: MIT
// Stands for a person's own copy of a plugin that is also built in: it defines the same global name.
{
    const shipped = window.CopyCode;
    window.CopyCode = () => {
        window.ownCopyCode = true;
        return shipped();
    };
}
