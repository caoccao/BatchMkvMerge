/*
*   Copyright (c) 2026-2027. caoccao.com Sam Cao
*   All rights reserved.

*   Licensed under the Apache License, Version 2.0 (the "License");
*   you may not use this file except in compliance with the License.
*   You may obtain a copy of the License at

*   http://www.apache.org/licenses/LICENSE-2.0

*   Unless required by applicable law or agreed to in writing, software
*   distributed under the License is distributed on an "AS IS" BASIS,
*   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
*   See the License for the specific language governing permissions and
*   limitations under the License.
*/

use serde::Deserialize;

use crate::config::{ConfigFormatField, FormatPrecision, FormatUnit, SizeUnits};

#[derive(Deserialize)]
enum StoredUnit {
  KMi,
  KMiGi,
  KMiGiTi,
  #[serde(untagged)]
  Current(FormatUnit),
}

impl Default for StoredUnit {
  fn default() -> Self {
    Self::Current(FormatUnit::default())
  }
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub(crate) struct StoredNumberFormat {
  precision: FormatPrecision,
  unit: StoredUnit,
  #[serde(rename = "sizeUnits")]
  size_units: SizeUnits,
}

impl From<StoredNumberFormat> for ConfigFormatField {
  fn from(stored: StoredNumberFormat) -> Self {
    // Despite their labels, the old Mi/Gi/Ti options divided by powers of 1000.
    let (unit, size_units) = match stored.unit {
      StoredUnit::KMi => (FormatUnit::KM, SizeUnits::Decimal),
      StoredUnit::KMiGi => (FormatUnit::KMG, SizeUnits::Decimal),
      StoredUnit::KMiGiTi => (FormatUnit::KMGT, SizeUnits::Decimal),
      StoredUnit::Current(unit) => (unit, stored.size_units),
    };
    Self {
      precision: stored.precision,
      unit,
      size_units,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use serde_json::json;

  #[test]
  fn missing_size_units_use_the_platform_default() {
    let format: ConfigFormatField = serde_json::from_value(json!({ "unit": "KM" })).unwrap();
    let expected = if cfg!(target_os = "macos") {
      SizeUnits::Decimal
    } else {
      SizeUnits::Binary
    };
    assert_eq!(format.size_units, expected);
    assert_eq!(format.precision, FormatPrecision::Two);
    assert_eq!(format.unit, FormatUnit::KM);
  }

  #[test]
  fn legacy_units_keep_their_decimal_scale_and_limit() {
    for (legacy, current) in [("KMi", "KM"), ("KMiGi", "KMG"), ("KMiGiTi", "KMGT")] {
      let format: ConfigFormatField = serde_json::from_value(json!({ "precision": "One", "unit": legacy })).unwrap();
      assert_eq!(
        serde_json::to_value(format).unwrap(),
        json!({ "precision": "One", "unit": current, "sizeUnits": "Decimal" })
      );
    }
  }

  #[test]
  fn explicit_size_units_and_three_decimal_places_round_trip() {
    for units in ["Binary", "Decimal"] {
      let value = json!({ "precision": "Three", "unit": "KMGT", "sizeUnits": units });
      let format: ConfigFormatField = serde_json::from_value(value.clone()).unwrap();
      assert_eq!(serde_json::to_value(format).unwrap(), value);
    }
  }
}
