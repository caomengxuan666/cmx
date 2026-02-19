#!/bin/bash
# CMX uninstall script

echo "🗑️  Uninstalling CMX..."

# Delete wrapper script and executable
echo "📥 Uninstalling executable..."
rm -f ~/.cargo/bin/cmx
rm -f ~/.cargo/bin/cmx-bin

# Delete library files
echo "📚 Deleting library files..."
rm -rf ~/.cargo/bin/lib

# Ask whether to delete configuration files
read -p "Delete config files and models? (y/n) " -n 1 -r
echo
if [[ $REPLY =~ ^[Yy]$ ]]; then
    echo "🗑️  Deleting config directory..."
    rm -rf ~/.cmx
fi

echo ""
echo "✅ Uninstall complete!"
